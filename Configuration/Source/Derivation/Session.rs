//! # Derivation::Session: single-owner completion session over the shared Deriver
//!
//! ## Contract
//!
//! - `Start(Options, Sink)` spawns one `Reactor::Job` broker (the canonical
//!   keyed single-flight owner) over the process-wide
//!   `Catalog::Shared_Machine()` (including its `Facts::Prelude`);
//!   `Start_With(Options, Arc<Machine>, Sink)` is the same session over a
//!   caller-owned machine (custom `FileStore`, prelude or an isolated
//!   `Machine::New()` in tests). The broker owns the in-flight table,
//!   generation, bounded outcome ledger, cumulative counters, cooperative
//!   cancel tokens, deadlines, cancellation and `Latest<Arc<Snapshot>>`; this
//!   module owns only the Deriver domain work and the projection of the
//!   broker's records and events into the session's typed public vocabulary.
//! - The flight key is `(Kind, ID, Root)`: requests with the same key share one
//!   in-flight operation and one reply, so two concurrent first derivations of
//!   the same key compute once instead of racing the machine's memo. Distinct
//!   keys, kinds or roots never share work. The request key is the exact
//!   catalog id and root, not a guessed content key: the machine computes the
//!   content-addressed key only after the prelude has refreshed inputs.
//! - Typed `Handle::{Derive,Emit,Check}` are the async API returning
//!   `Certificate`, `Vec<Emitted>` and the stale-artifact list. The worker maps
//!   one catalog id to `Catalog::Find(ID)` and calls the existing
//!   `Entry::{Run,Emit,Check}`; the session never re-implements a domain.
//!   Unknown ids are a typed `Hosted::Derivation::Error` naming
//!   `Derivation.Session`. `Check` enters `Facts::Read_Only` on the blocking
//!   worker thread, so the shared machine's `Facts::Prelude` verifies facts
//!   read-only and never regenerates them. `Derive`/`Emit` keep the prelude's
//!   auto-regeneration behavior.
//! - Each admitted request is an operation with a generational `RequestKey`, a
//!   total deadline (`Options::Timeout`) and bounded in-flight permits
//!   (`Options::Max_In_Flight`). Admission never waits: the broker refuses with
//!   `Overloaded` (counted, typed reply) when every permit is held. Domain work
//!   runs on `Hosted::Execution::Spawn::Blocking` (`Lane::Background`), never
//!   on the actor task.
//! - Cancellation: `Cancel`, `Cancel_All`, `Invalidate` and handle drop settle
//!   live operations as `Cancelled`. A derivation is synchronous CPU/IO owned
//!   by the domain, so cancellation stops waiting and rejects the result at the
//!   next await boundary; it cannot preempt an in-progress `Domain::Derive`.
//! - Stale results: `Invalidate` clears the machine's in-memory memo, bumps the
//!   broker generation, supersedes every in-flight flight, replies to its
//!   waiters and cancels the operations. A completion whose operation key is no
//!   longer live, or whose flight generation differs, is recorded as `Stale`
//!   and never applied.
//! - Outcomes are a closed vocabulary (`Record_Kind`); every settlement is
//!   appended to a bounded ledger (evictions counted in `Ledger_Dropped`).
//!   Counters cover submitted, coalesced, completed, failed, cancelled, timed
//!   out, rejected, stale and invalidated; events mirror transitions through
//!   the broker's outbox sink in order. Refused submissions count `Rejected`
//!   and emit `Event::Rejected` without appending a ledger row, preserving the
//!   original session ledger.
//! - Shutdown: the last external `Handle` drops its broker handle, which sends
//!   graceful shutdown: the broker supersedes in-flight flights with the
//!   shutdown reason, replies to waiters, drops its `Operations` handle, aborts
//!   the forwarding proactor and ends its session task. `Drop` uses
//!   `try_current()` and never panics.
//!
//! ## Limits
//!
//! - `Start`/`Start_With` require a Tokio runtime context (they spawn the
//!   broker); they panic otherwise, exactly like `Actor::spawn`. `Snapshot()`
//!   and `is_closed()` need no runtime.
//! - A dropped operation's blocking task may finish its current derivation; the
//!   broker's completion for it is discarded and the session never applies it.
//! - The bounded ledger keeps outcome summaries, not `Certificate` values;
//!   callers that need the certificate await `Derive`.
//! - Dropping the last `Handle` outside a Tokio runtime sends shutdown with
//!   `try_send` (best effort); if the mailbox is full the actor drains the
//!   queued commands and ends when the runtime is torn down.
//! - `Invalidate` clears the machine memo immediately before asking the broker
//!   to bump its generation; the two steps are not one atomic transaction, so a
//!   request admitted in that window is still superseded by the broker.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use ::Reactor::{
	Job::{
		self,
		CancelToken,
		Event as BrokerEvent,
		Handle as BrokerHandle,
		JobError,
		Options as BrokerOptions,
		Record as BrokerRecord,
		RecordCause,
		RecordKind as BrokerRecordKind,
		Snapshot as BrokerSnapshot,
	},
	RequestKey,
};
use Hosted::Derivation::{Certificate, Emitted, Error, Machine};

/// Which catalog entry point a request runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
	/// `Entry::Run`: derive and return the certificate.
	Derive,

	/// `Entry::Emit`: derive and write artifacts write-if-changed.
	Emit,

	/// `Entry::Check`: derive and compare artifacts with disk, read-only.
	Check,
}

/// The typed value returned by one catalog entry point.
#[derive(Clone, Debug)]
pub enum Reply {
	Derived(Certificate),

	Emitted(Vec<Emitted>),

	Checked(Vec<String>),
}

/// Bounds and deadline of one derivation session.
#[derive(Clone, Debug)]
pub struct Options {
	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum admitted operations holding a permit (clamped `1..=64`).
	pub Max_In_Flight: usize,

	/// Total deadline of one operation.
	pub Timeout: Duration,

	/// Bounded outcome ledger capacity (`0..=1024`; zero retains nothing and
	/// counts every record as dropped).
	pub Ledger: usize,
}

impl Default for Options {
	fn default() -> Self {
		Options {
			Capacity: 64,

			Completion_Capacity: 64,

			Max_In_Flight: 4,

			Timeout: Duration::from_secs(3600),

			Ledger: 64,
		}
	}
}

impl Options {
	/// Clamp every bound into its documented range.
	fn Normalized(mut self) -> Self {
		self.Capacity = self.Capacity.clamp(1, 4096);

		self.Completion_Capacity = self.Completion_Capacity.clamp(1, 4096);

		self.Max_In_Flight = self.Max_In_Flight.clamp(1, 64);

		self.Ledger = self.Ledger.min(1024);

		self
	}

	/// Translate the session bounds into the shared broker's bounds.
	fn Broker(&self) -> BrokerOptions {
		BrokerOptions {
			capacity: self.Capacity,

			completion_capacity: self.Completion_Capacity,

			max_in_flight: self.Max_In_Flight,

			timeout: self.Timeout,

			ledger: self.Ledger,

			ledger_rejected: false,
		}
	}
}

/// Lifecycle counters of one session, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	/// Operations admitted to the broker (one per distinct flight key).
	pub Submitted: u64,

	/// Duplicate requests that joined an existing in-flight operation.
	pub Coalesced: u64,

	/// Operations settled `Completed(Ok(_))`.
	pub Completed: u64,

	/// Operations settled with a `Hosted::Derivation::Error`.
	pub Failed: u64,

	/// Operations settled `Cancelled`.
	pub Cancelled: u64,

	/// Operations settled `TimedOut`.
	pub Timed_Out: u64,

	/// Admissions refused because the in-flight bound was reached or the
	/// runtime was closed.
	pub Rejected: u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale: u64,

	/// In-flight entries superseded by `Invalidate` or `Shutdown`.
	pub Invalidated: u64,
}

/// Closed outcome vocabulary of one ledger record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record_Kind {
	/// The operation returned `Ok(Reply)`.
	Completed,

	/// The operation returned a `Hosted::Derivation::Error`.
	Failed,

	/// The operation was cancelled before settlement.
	Cancelled,

	/// The operation exceeded `Options::Timeout`.
	Timed_Out,

	/// A live entry was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer live.
	Stale,
}

/// One bounded outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	pub Op: RequestKey,

	pub ID: String,

	pub Root: PathBuf,

	pub Kind: Kind,

	/// Session generation the operation was admitted under.
	pub Generation: u64,

	pub Outcome: Record_Kind,

	/// The refusal/cancellation message, when the row is not a success.
	pub Message: Option<String>,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
	Started {
		Op: RequestKey,

		ID: String,

		Root: PathBuf,

		Kind: Kind,
	},

	Coalesced {
		ID: String,

		Root: PathBuf,

		Kind: Kind,
	},

	Settled {
		Op: RequestKey,

		ID: String,

		Kind: Kind,

		Outcome: Record_Kind,

		Message: Option<String>,
	},

	Stale {
		Op: RequestKey,
	},

	Rejected {
		ID: String,

		Root: PathBuf,

		Kind: Kind,
	},

	Invalidated {
		Generation: u64,

		Superseded: usize,
	},

	Shutdown {
		Cancelled: usize,
	},
}

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	pub Generation: u64,

	pub In_Flight: usize,

	pub Closed: bool,

	pub Max_In_Flight: usize,

	pub Counters: Counters,

	/// Retained ledger rows, oldest first.
	pub Ledger: Vec<Record>,

	/// Cumulative ledger evictions.
	pub Ledger_Dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime: Option<::Reactor::MetricsSnapshot>,
}

/// The logical single-flight key: entry point, catalog id and root.
type Flight_Key = (Kind, String, PathBuf);

/// Which machine a session drives: the shared catalog machine or a caller's.
#[derive(Clone)]
enum Engine {
	Shared(&'static Machine),

	Owned(Arc<Machine>),
}

impl Engine {
	fn Machine(&self) -> &Machine {
		match self {
			Engine::Shared(Machine) => *Machine,

			Engine::Owned(Machine) => Machine.as_ref(),
		}
	}
}

/// The blocking worker: resolve the catalog row and call its entry point.
fn Run_Work(
	Engine: &Engine,

	ID: &str,

	Root: &Path,

	Kind: Kind,
) -> Result<Reply, Error> {
	let Entry = crate::Derivation::Catalog::Find(ID).ok_or_else(|| {
		Error::Fn("Derivation.Session", format!("unknown derivation id `{ID}`"))
	})?;

	let Machine = Engine.Machine();

	match Kind {
		Kind::Derive => Ok(Reply::Derived((Entry.Run)(Machine, Root)?)),

		Kind::Emit => Ok(Reply::Emitted((Entry.Emit)(Machine, Root)?)),

		Kind::Check => {
			// The shared machine's Prelude runs on this worker thread; enter
			// the read-only guard here so it verifies facts and never
			// regenerates them for a Check request.
			let _Read_Only = ::Facts::Read_Only::Enter();

			Ok(Reply::Checked((Entry.Check)(Machine, Root)?))
		},
	}
}

/// Map a broker record kind into the session's closed outcome vocabulary.
fn Map_Outcome(Kind: BrokerRecordKind) -> Option<Record_Kind> {
	match Kind {
		BrokerRecordKind::Completed => Some(Record_Kind::Completed),

		BrokerRecordKind::Failed => Some(Record_Kind::Failed),

		BrokerRecordKind::Cancelled => Some(Record_Kind::Cancelled),

		BrokerRecordKind::TimedOut => Some(Record_Kind::Timed_Out),

		BrokerRecordKind::Invalidated => Some(Record_Kind::Invalidated),

		BrokerRecordKind::Stale => Some(Record_Kind::Stale),

		// Refused submissions are counted and emitted as events, never ledgered
		// by this session (`ledger_rejected: false`).
		BrokerRecordKind::Rejected => None,
	}
}

/// Format the session's ledger/event message for a broker cause and error.
fn Message_Of(
	Cause: RecordCause,

	Error: Option<&Error>,

	Timeout: Duration,
) -> Option<String> {
	match Cause {
		RecordCause::Completed => None,

		RecordCause::Failed => Error.map(|Each| Each.to_string()),

		RecordCause::Cancelled => {
			Some(
				Error::Fn(
					"Derivation.Session",
					"derivation request was cancelled",
				)
				.to_string(),
			)
		},

		RecordCause::TimedOut => {
			Some(
				Error::Fn(
					"Derivation.Session",
					format!("derivation exceeded the {:?} deadline", Timeout),
				)
				.to_string(),
			)
		},

		RecordCause::Superseded => {
			Some(String::from("derivation request superseded by invalidation"))
		},

		RecordCause::Shutdown => {
			Some(String::from("derivation session is shutting down"))
		},

		RecordCause::Stale => {
			Some(String::from("completion for a stale or unknown operation"))
		},

		// Refusal causes never reach a ledger row or a `Settled` event.
		RecordCause::Overloaded | RecordCause::Closed => None,
	}
}

/// Project one broker ledger row into the session's public record.
fn Map_Record(
	Row: BrokerRecord<Flight_Key, Error>,

	Timeout: Duration,
) -> Option<Record> {
	let Outcome = Map_Outcome(Row.kind)?;

	let (Kind, ID, Root) = match Row.key {
		Some((Kind, ID, Root)) => (Kind, ID, Root),

		None => (Kind::Derive, String::new(), PathBuf::new()),
	};

	let Message = Message_Of(Row.cause, Row.error.as_ref(), Timeout);

	Some(Record {
		Op: Row.op.unwrap_or_default(),
		ID,
		Root,
		Kind,
		Generation: Row.generation,
		Outcome,
		Message,
	})
}

/// Project one broker snapshot into the session's public snapshot.
fn Map_Snapshot(
	Source: BrokerSnapshot<Flight_Key, Error>,

	Timeout: Duration,
) -> Snapshot {
	Snapshot {
		Generation: Source.generation,

		In_Flight: Source.in_flight,

		Closed: Source.closed,

		Max_In_Flight: Source.max_in_flight,

		Counters: Counters {
			Submitted: Source.counters.submitted.Value(),

			Coalesced: Source.counters.coalesced.Value(),

			Completed: Source.counters.completed.Value(),

			Failed: Source.counters.failed.Value(),

			Cancelled: Source.counters.cancelled.Value(),

			Timed_Out: Source.counters.timed_out.Value(),

			Rejected: Source.counters.rejected.Value(),

			Stale: Source.counters.stale.Value(),

			Invalidated: Source.counters.invalidated.Value(),
		},

		Ledger: Source
			.ledger
			.into_iter()
			.filter_map(|Row| Map_Record(Row, Timeout))
			.collect(),

		Ledger_Dropped: Source.ledger_dropped,

		Runtime: Source.runtime,
	}
}

/// Project one broker transition event into the session's public event.
fn Map_Event(
	Source: BrokerEvent<Flight_Key, Error>,

	Timeout: Duration,
) -> Event {
	match Source {
		BrokerEvent::Started { key: (Kind, ID, Root), op, generation: _ } => {
			Event::Started { Op: op, ID, Root, Kind }
		},

		BrokerEvent::Coalesced { key: (Kind, ID, Root), op: _ } => {
			Event::Coalesced { ID, Root, Kind }
		},

		BrokerEvent::Settled {
			key: (Kind, ID, _Root),

			op,

			kind: _,

			cause,

			error,
		} => {
			let Outcome = match cause {
				RecordCause::Completed => Record_Kind::Completed,

				RecordCause::Failed => Record_Kind::Failed,

				RecordCause::Cancelled => Record_Kind::Cancelled,

				RecordCause::TimedOut => Record_Kind::Timed_Out,

				RecordCause::Superseded | RecordCause::Shutdown => {
					Record_Kind::Invalidated
				},

				RecordCause::Stale => Record_Kind::Stale,

				RecordCause::Overloaded | RecordCause::Closed => {
					Record_Kind::Failed
				},
			};

			Event::Settled {
				Op: op,

				ID,

				Kind,

				Outcome,

				Message: Message_Of(cause, error.as_ref(), Timeout),
			}
		},

		BrokerEvent::Stale { op } => Event::Stale { Op: op },

		BrokerEvent::Rejected { key: (Kind, ID, Root), reason: _ } => {
			Event::Rejected { ID, Root, Kind }
		},

		BrokerEvent::Invalidated { generation, superseded } => {
			Event::Invalidated {
				Generation: generation,

				Superseded: superseded,
			}
		},

		BrokerEvent::Shutdown { cancelled } => {
			Event::Shutdown { Cancelled: cancelled }
		},
	}
}

/// Cheap cloneable handle to one running derivation session.
#[derive(Clone)]
pub struct Handle {
	Inner: Arc<Handle_Inner>,
}

struct Handle_Inner {
	/// The canonical keyed single-flight broker that owns session state.
	Broker: BrokerHandle<Flight_Key, Reply, Error>,

	/// Which machine the blocking workers drive.
	Engine: Engine,

	/// Normalized total deadline used to format timeout messages.
	Timeout: Duration,

	/// Normalized permit bound used to format capacity messages.
	Max_In_Flight: usize,
}

impl Handle {
	/// The newest published session snapshot (lock-free, never awaits).
	pub fn Snapshot(&self) -> Snapshot {
		Map_Snapshot(self.Inner.Broker.snapshot(), self.Inner.Timeout)
	}

	/// Whether the session refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Broker.is_closed() }

	/// Map a broker failure into the session's typed domain error.
	fn Map_Error(&self, Failure: JobError<Error>) -> Error {
		match Failure {
			JobError::Failed(Why) | JobError::Degraded(Why) => Why,

			JobError::Cancelled => {
				Error::Fn(
					"Derivation.Session",
					"derivation request was cancelled",
				)
			},

			JobError::TimedOut => {
				Error::Fn(
					"Derivation.Session",
					format!(
						"derivation exceeded the {:?} deadline",
						self.Inner.Timeout
					),
				)
			},

			JobError::Overloaded => {
				Error::Fn(
					"Derivation.Session",
					format!(
						"derivation session is at capacity ({} in flight); retry \
						 later",
						self.Inner.Max_In_Flight
					),
				)
			},

			JobError::Superseded => {
				Error::Fn(
					"Derivation.Session",
					"derivation request superseded by invalidation",
				)
			},

			JobError::Shutdown => {
				Error::Fn(
					"Derivation.Session",
					"derivation session is shutting down",
				)
			},

			JobError::Closed => {
				Error::Fn(
					"Derivation.Session",
					match self.Inner.Broker.is_closed() {
						true => "session is shut down",

						false => "session is closed",
					},
				)
			},
		}
	}

	async fn Run(
		&self,

		ID: String,

		Root: PathBuf,

		Kind: Kind,
	) -> Result<Reply, Error> {
		let Key: Flight_Key = (Kind, ID.clone(), Root.clone());

		let Engine = self.Inner.Engine.clone();

		let Outcome = self
			.Inner
			.Broker
			.submit(Key, move |_Token: CancelToken| {
				async move {
					let Task = Hosted::Execution::Spawn::Blocking(
						Hosted::Execution::Lane::ExecutionLane::Background,
						move || Run_Work(&Engine, &ID, &Root, Kind),
					)
					.await;

					Task.await.map_err(|Why| {
						Error::Fn(
							"Derivation.Session",
							format!("derivation worker failed: {Why}"),
						)
					})?
				}
			})
			.await;

		Outcome.map_err(|Failure| self.Map_Error(Failure))
	}

	/// Derive one catalog id at `Root` and return its certificate.
	///
	/// # Errors
	///
	/// Returns the domain error, an unknown-id error, the cancellation/timeout
	/// message or a shutdown/capacity refusal.
	pub async fn Derive(
		&self,

		ID: impl Into<String>,

		Root: impl Into<PathBuf>,
	) -> Result<Certificate, Error> {
		match self.Run(ID.into(), Root.into(), Kind::Derive).await? {
			Reply::Derived(Certificate) => Ok(Certificate),

			_ => {
				Err(Error::Fn(
					"Derivation.Session",
					"session returned the wrong reply variant",
				))
			},
		}
	}

	/// Derive one catalog id and write its artifacts write-if-changed.
	///
	/// # Errors
	///
	/// Returns the domain/emit error, an unknown-id error, the cancellation or
	/// timeout message or a shutdown/capacity refusal.
	pub async fn Emit(
		&self,

		ID: impl Into<String>,

		Root: impl Into<PathBuf>,
	) -> Result<Vec<Emitted>, Error> {
		match self.Run(ID.into(), Root.into(), Kind::Emit).await? {
			Reply::Emitted(Emitted) => Ok(Emitted),

			_ => {
				Err(Error::Fn(
					"Derivation.Session",
					"session returned the wrong reply variant",
				))
			},
		}
	}

	/// Derive one catalog id and compare its artifacts with disk, read-only.
	///
	/// # Errors
	///
	/// Returns the domain error, an unknown-id error, the cancellation/timeout
	/// message or a shutdown/capacity refusal.
	pub async fn Check(
		&self,

		ID: impl Into<String>,

		Root: impl Into<PathBuf>,
	) -> Result<Vec<String>, Error> {
		match self.Run(ID.into(), Root.into(), Kind::Check).await? {
			Reply::Checked(Stale) => Ok(Stale),

			_ => {
				Err(Error::Fn(
					"Derivation.Session",
					"session returned the wrong reply variant",
				))
			},
		}
	}

	/// Clear the machine's in-memory memo, supersede every in-flight operation
	/// and return the new session generation.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Invalidate(&self) -> Result<u64, String> {
		self.Inner.Engine.Machine().Invalidate();

		self.Inner
			.Broker
			.invalidate()
			.await
			.map_err(|_| String::from("derivation session is closed"))
	}

	/// Cancel one live operation by its generational key.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel(&self, Op: RequestKey) -> Result<bool, String> {
		self.Inner
			.Broker
			.cancel(Op)
			.await
			.map_err(|_| String::from("derivation session is closed"))
	}

	/// Cancel every live operation.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel_All(&self) -> Result<usize, String> {
		self.Inner
			.Broker
			.cancel_all()
			.await
			.map_err(|_| String::from("derivation session is closed"))
	}
}

/// Spawn one derivation session over the shared catalog machine.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start(
	Options: Options,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Launch(
		Options,
		Engine::Shared(crate::Derivation::Catalog::Shared_Machine()),
		Sink,
	)
}

/// Spawn one derivation session over a caller-owned machine.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start_With(
	Options: Options,

	Machine: Arc<Machine>,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Launch(Options, Engine::Owned(Machine), Sink)
}

fn Launch(
	Options: Options,

	Engine: Engine,

	mut Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let Timeout = Options.Timeout;

	let Max_In_Flight = Options.Max_In_Flight;

	let (Broker, _Runner) =
		Job::start::<Flight_Key, Reply, Error>(Options.Broker(), move |Each| {
			Sink(Map_Event(Each, Timeout))
		});

	Handle {
		Inner: Arc::new(Handle_Inner {
			Broker,
			Engine,
			Timeout,
			Max_In_Flight,
		}),
	}
}

/// Environment switch for the opt-in derivation session.
pub const Gate_Env: &str = "LAND_REACTOR_DERIVATIONS";

/// Whether the opt-in derivation session is requested
/// (`LAND_REACTOR_DERIVATIONS` truthy: `1`, `true`, `on`, `yes` or `enabled`).
/// Off by default, so the synchronous `Catalog` helpers stay the default path.
pub fn Requested() -> bool {
	Hosted::Environment::Read::String(Gate_Env)
		.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

	fn Owned() -> Handle {
		Start_With(Options::default(), Arc::new(Machine::New()), |_| {})
	}

	#[tokio::test]
	async fn Coalesces_Two_Queued_Derive_Requests_For_The_Same_Key() {
		let Handle = Owned();

		let Root = Root();

		// Both requests are queued before the session actor runs, so the actor
		// drains them in one batch: the first admits the operation and the
		// second joins it before the blocking task can settle.
		let (First, Second) = tokio::join!(
			Handle.Derive("tools.build-config", Root.clone()),
			Handle.Derive("tools.build-config", Root.clone()),
		);

		let Second = Second.expect("second derive");

		assert_eq!(
			First.expect("first derive").Key,
			Second.Key,
			"both callers share one outcome"
		);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		assert_eq!(View.Counters.Completed, 1);

		assert_eq!(View.In_Flight, 0);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Outcome, Record_Kind::Completed);

		assert_eq!(View.Ledger[0].Kind, Kind::Derive);

		assert_eq!(View.Ledger[0].ID, "tools.build-config");

		assert_eq!(View.Ledger[0].Message, None);
	}

	#[tokio::test]
	async fn Invalidate_Supersedes_Queued_Derive_And_Late_Result_Is_Stale() {
		let Handle = Owned();

		let Root = Root();

		// Queue the derive and the invalidation before the actor runs so the
		// invalidation supersedes the admitted flight in the same batch.
		let (Run, Invalidate) = tokio::join!(
			Handle.Derive("tools.build-config", Root),
			Handle.Invalidate(),
		);

		let Refused =
			Run.expect_err("invalidate must supersede the in-flight request");

		assert_eq!(Refused.Domain, "Derivation.Session");

		assert!(Refused.Message.contains("superseded"), "{}", Refused.Message);

		assert_eq!(Invalidate.expect("invalidate reply"), 1);

		// Let the already-admitted operation settle; its completion must be
		// rejected as stale instead of being applied to the new generation.
		for _ in 0..2000 {
			if Handle.Snapshot().Counters.Stale == 1 {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		assert_eq!(View.Generation, 1);

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Invalidated, 1);

		assert_eq!(View.Counters.Stale, 1);

		assert_eq!(View.Counters.Completed, 0);

		assert_eq!(View.In_Flight, 0);

		assert!(
			View.Ledger
				.iter()
				.any(|Each| Each.Outcome == Record_Kind::Invalidated)
		);

		assert!(
			View.Ledger.iter().any(|Each| Each.Outcome == Record_Kind::Stale)
		);

		assert!(View.Ledger.iter().any(|Each| {
			Each.Message.as_deref()
				== Some("derivation request superseded by invalidation")
		}));
	}
}

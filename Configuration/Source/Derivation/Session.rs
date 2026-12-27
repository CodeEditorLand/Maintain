//! # Derivation::Session: single-owner completion session over the shared Deriver
//!
//! ## Contract
//!
//! - `Start(Options, Sink)` spawns one `Reactor` session that owns the
//!   process-wide `Catalog::Shared_Machine()` (including its `Facts::Prelude`),
//!   the in-flight table, generation, counters, bounded outcome ledger and
//!   `Latest<Arc<Snapshot>>`. `Start_With(Options, Arc<Machine>, Sink)` is the
//!   same session over a caller-owned machine (custom `FileStore`, prelude or
//!   an isolated `Machine::New()` in tests).
//! - Typed `Command::Run { ID, Root, Kind, Reply }` maps one catalog id to
//!   `Catalog::Find(ID)` and calls the existing `Entry::{Run,Emit,Check}`; the
//!   session never re-implements a domain. Unknown ids are a typed
//!   `Hosted::Derivation::Error` naming `Derivation.Session`.
//! - `Handle::{Derive,Emit,Check}` are the typed async API returning
//!   `Certificate`, `Vec<Emitted>` and the stale-artifact list; `Check` enters
//!   `Facts::Read_Only` on the blocking worker thread, so the shared machine's
//!   `Facts::Prelude` verifies facts read-only and never regenerates them.
//!   `Derive`/`Emit` keep the prelude's auto-regeneration behavior.
//! - Single-flight: requests with the same `(Kind, ID, Root)` share one
//!   in-flight operation and one reply, so two concurrent first derivations of
//!   the same key compute once instead of racing the machine's memo. Distinct
//!   keys, kinds or roots never share work. The request key is the exact
//!   catalog id and root, not a guessed content key: the machine computes the
//!   content-addressed key only after the prelude has refreshed inputs.
//! - Each admitted request is a `Reactor::Operation::Operations` entry with a
//!   generational `RequestKey`, a total deadline (`Options::Timeout`) and
//!   bounded in-flight permits (`Options::Max_In_Flight`). Admission never
//!   waits: `try_submit_timeout` refuses with `Overloaded` (counted, typed
//!   reply) when every permit is held. Domain work runs on
//!   `tokio::task::spawn_blocking`, never on the actor task.
//! - Cancellation: `Cancel`, `Cancel_All`, `Invalidate` and handle drop settle
//!   live operations as `Cancelled`. A derivation is synchronous CPU/IO owned
//!   by the domain, so cancellation stops waiting and rejects the result at the
//!   next await boundary; it cannot preempt an in-progress `Domain::Derive`.
//! - Stale results: `Invalidate` increments the session generation, clears the
//!   machine's in-memory memo, removes every in-flight entry, replies to their
//!   waiters and cancels the operations. A completion whose operation key is no
//!   longer live, or whose entry generation differs, is recorded as `Stale` and
//!   never applied.
//! - Outcomes are a closed vocabulary (`Record_Kind`); every settlement is
//!   appended to a `Ring` bounded by `Options::Ledger` (evictions counted in
//!   `Ledger_Dropped`). Counters cover submitted, coalesced, completed, failed,
//!   cancelled, timed out, rejected, stale and invalidated; events mirror
//!   transitions through the actor `Outbox`.
//! - Shutdown: the last external `Handle` sends `Shutdown`; the session cancels
//!   in-flight work, replies to waiters, drops its `Operations` handle, aborts
//!   the forwarding proactor and releases its own mailbox clone so the actor
//!   task drains and ends. `Drop` uses `try_current()` and never panics.
//!
//! ## Limits
//!
//! - `Start`/`Start_With` require a Tokio runtime context (they spawn the actor
//!   and forwarding proactor); they panic otherwise, exactly like
//!   `Actor::spawn`. `Snapshot()` and `is_closed()` need no runtime.
//! - A dropped operation's blocking task may finish its current derivation; the
//!   `Operations` completion for it is discarded and the session never applies
//!   it.
//! - The bounded ledger keeps outcome summaries, not `Certificate` values;
//!   callers that need the certificate await `Derive`.
//! - Dropping the last `Handle` outside a Tokio runtime sends `Shutdown` with
//!   `try_send` (best effort); if the mailbox is full the actor drains the
//!   queued commands and ends when the runtime is torn down.

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::Duration,
};

use ::Reactor::{
	Actor::{
		Outbox,
		Proactor as ProactorTrait,
		Reactor as ReactorTrait,
		ReactorHandle,
		spawn,
	},
	Completion,
	Latest,
	Operations,
	Outcome as Operation_Outcome,
	RequestKey,
	Ring,
	SubmitError,
	spawn_operations,
};
use Hosted::Derivation::{Certificate, Emitted, Error, Machine};
use tokio::sync::oneshot;

/// Which catalog entry point a request runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
	pub Capacity:usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity:usize,

	/// Maximum admitted operations holding a permit (clamped `1..=64`).
	pub Max_In_Flight:usize,

	/// Total deadline of one operation.
	pub Timeout:Duration,

	/// Bounded outcome ledger capacity (`0..=1024`; zero retains nothing and
	/// counts every record as dropped).
	pub Ledger:usize,
}

impl Default for Options {
	fn default() -> Self {
		Options {
			Capacity:64,
			Completion_Capacity:64,
			Max_In_Flight:4,
			Timeout:Duration::from_secs(3600),
			Ledger:64,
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
}

/// Lifecycle counters of one session, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	/// Operations admitted to `Operations` (one per distinct flight key).
	pub Submitted:u64,

	/// Duplicate requests that joined an existing in-flight operation.
	pub Coalesced:u64,

	/// Operations settled `Completed(Ok(_))`.
	pub Completed:u64,

	/// Operations settled with a `Hosted::Derivation::Error`.
	pub Failed:u64,

	/// Operations settled `Cancelled`.
	pub Cancelled:u64,

	/// Operations settled `TimedOut`.
	pub Timed_Out:u64,

	/// Admissions refused because the in-flight bound was reached or the
	/// runtime was closed.
	pub Rejected:u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale:u64,

	/// In-flight entries superseded by `Invalidate` or `Shutdown`.
	pub Invalidated:u64,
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
	pub Op:RequestKey,

	pub ID:String,

	pub Root:PathBuf,

	pub Kind:Kind,

	/// Session generation the operation was admitted under.
	pub Generation:u64,

	pub Outcome:Record_Kind,

	/// The refusal/cancellation message, when the row is not a success.
	pub Message:Option<String>,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
	Started {
		Op:RequestKey,
		ID:String,
		Root:PathBuf,
		Kind:Kind,
	},

	Coalesced {
		ID:String,
		Root:PathBuf,
		Kind:Kind,
	},

	Settled {
		Op:RequestKey,
		ID:String,
		Kind:Kind,
		Outcome:Record_Kind,
		Message:Option<String>,
	},

	Stale {
		Op:RequestKey,
	},

	Rejected {
		ID:String,
		Root:PathBuf,
		Kind:Kind,
	},

	Invalidated {
		Generation:u64,
		Superseded:usize,
	},

	Shutdown {
		Cancelled:usize,
	},
}

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	pub Generation:u64,

	pub In_Flight:usize,

	pub Closed:bool,

	pub Max_In_Flight:usize,

	pub Counters:Counters,

	/// Retained ledger rows, oldest first.
	pub Ledger:Vec<Record>,

	/// Cumulative ledger evictions.
	pub Ledger_Dropped:u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime:Option<::Reactor::MetricsSnapshot>,
}

/// Typed commands accepted by the session actor.
pub enum Command {
	Run {
		ID:String,
		Root:PathBuf,
		Kind:Kind,
		Reply:oneshot::Sender<Result<Reply, Error>>,
	},

	Invalidate {
		Reply:oneshot::Sender<u64>,
	},

	Cancel {
		Op:RequestKey,
		Reply:oneshot::Sender<bool>,
	},

	Cancel_All {
		Reply:oneshot::Sender<usize>,
	},

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<Reply, Error>),

	/// Internal graceful shutdown sent by the last external handle.
	Shutdown,
}

/// One in-flight operation plus every caller coalesced onto it.
struct Flight {
	Op:RequestKey,
	Generation:u64,
	Kind:Kind,
	ID:String,
	Root:PathBuf,
	Waiters:Vec<oneshot::Sender<Result<Reply, Error>>>,
}

type Flight_Key = (Kind, String, PathBuf);

type Actor_Slot = Arc<Mutex<Option<ReactorHandle<Command>>>>;

fn Slot_Lock(
	Slot:&Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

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

/// Forwards `Operations` completions into the session actor's bounded mailbox.
struct Forward;

impl ProactorTrait for Forward {
	type Completion = Completion<Reply, Error>;

	type Event = Completion<Reply, Error>;

	fn completed(
		&mut self,
		Completion:Self::Completion,
		out:&mut Outbox<Self::Event>,
	) {
		out.push(Completion);
	}
}

/// The blocking worker: resolve the catalog row and call its entry point.
fn Run_Work(
	Engine:&Engine,
	ID:&str,
	Root:&Path,
	Kind:Kind,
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
			let _Read_Only = crate::Facts::Read_Only::Enter();

			Ok(Reply::Checked((Entry.Check)(Machine, Root)?))
		},
	}
}

/// The single owner of derivation session state.
struct Owner {
	Options:Options,

	Engine:Engine,

	Operations:Option<Operations<Reply, Error>>,

	Forward_Task:Option<tokio::task::JoinHandle<()>>,

	Actor_Slot:Actor_Slot,

	View:Latest<Arc<Snapshot>>,

	In_Flight:HashMap<Flight_Key, Flight>,

	Generation:u64,

	Ledger:Ring<Record>,

	Counters:Counters,

	Closed:bool,
}

impl Owner {
	/// Publish a fresh immutable view after every state transition.
	fn Publish(&self) {
		let Snapshot = Snapshot {
			Generation:self.Generation,
			In_Flight:self.In_Flight.len(),
			Closed:self.Closed,
			Max_In_Flight:self.Options.Max_In_Flight,
			Counters:self.Counters,
			Ledger:self.Ledger.iter().cloned().collect(),
			Ledger_Dropped:self.Ledger.dropped(),
			Runtime:self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}

	/// Append one row to the bounded outcome ledger.
	fn Record(&mut self, Record:Record) { let _ = self.Ledger.push(Record); }

	/// Remove the live flight owning `Op`, if any.
	fn Take_Flight(&mut self, Op:RequestKey) -> Option<Flight> {
		let Key = self
			.In_Flight
			.iter()
			.find_map(|(Key, Flight)| (Flight.Op == Op).then(|| Key.clone()))?;

		self.In_Flight.remove(&Key)
	}

	/// Record a completion that no live flight (or no live generation) owns.
	fn Stale_Completion(&mut self, Op:RequestKey, out:&mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record(Record {
			Op,
			ID:String::new(),
			Root:PathBuf::new(),
			Kind:Kind::Derive,
			Generation:self.Generation,
			Outcome:Record_Kind::Stale,
			Message:Some(String::from(
				"completion for a stale or unknown operation",
			)),
		});

		out.push(Event::Stale { Op });

		self.Publish();
	}

	/// Settle one admitted operation: update counters, ledger, events, waiters
	/// and the published snapshot. The state transition is never skipped when a
	/// waiter has already gone away.
	fn Settle(
		&mut self,
		Op:RequestKey,
		Flight:Flight,
		Outcome:Operation_Outcome<Result<Reply, Error>, Error>,
		out:&mut Outbox<Event>,
	) {
		let (Kind, Reply):(Record_Kind, Result<Reply, Error>) = match Outcome {
			Operation_Outcome::Completed(Ok(Value)) => {
				(Record_Kind::Completed, Ok(Value))
			},

			Operation_Outcome::Completed(Err(Why))
			| Operation_Outcome::Failed(Why)
			| Operation_Outcome::Degraded(Why) => (Record_Kind::Failed, Err(Why)),

			Operation_Outcome::Cancelled => {
				(
					Record_Kind::Cancelled,
					Err(Error::Fn(
						"Derivation.Session",
						"derivation request was cancelled",
					)),
				)
			},

			Operation_Outcome::TimedOut => {
				(
					Record_Kind::Timed_Out,
					Err(Error::Fn(
						"Derivation.Session",
						format!(
							"derivation exceeded the {:?} deadline",
							self.Options.Timeout
						),
					)),
				)
			},
		};

		match Kind {
			Record_Kind::Completed => self.Counters.Completed += 1,

			Record_Kind::Failed => self.Counters.Failed += 1,

			Record_Kind::Cancelled => self.Counters.Cancelled += 1,

			Record_Kind::Timed_Out => self.Counters.Timed_Out += 1,

			_ => {},
		}

		let Message = Reply.as_ref().err().map(|Each| Each.to_string());

		self.Record(Record {
			Op,
			ID:Flight.ID.clone(),
			Root:Flight.Root,
			Kind:Flight.Kind,
			Generation:Flight.Generation,
			Outcome:Kind,
			Message:Message.clone(),
		});

		out.push(Event::Settled {
			Op,
			ID:Flight.ID,
			Kind:Flight.Kind,
			Outcome:Kind,
			Message,
		});

		for Waiter in Flight.Waiters {
			let _ = Waiter.send(Reply.clone());
		}

		self.Publish();
	}

	/// Admit one request or coalesce it onto the live flight for its key.
	fn Run(
		&mut self,
		ID:String,
		Root:PathBuf,
		Kind:Kind,
		Reply:oneshot::Sender<Result<Reply, Error>>,
		out:&mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply.send(Err(Error::Fn(
				"Derivation.Session",
				"session is shut down",
			)));

			return;
		}

		let Key = (Kind, ID.clone(), Root.clone());

		if let Some(Flight) = self.In_Flight.get_mut(&Key) {
			Flight.Waiters.push(Reply);

			self.Counters.Coalesced += 1;

			out.push(Event::Coalesced { ID, Root, Kind });

			self.Publish();

			return;
		}

		let Some(Operations) = self.Operations.as_ref() else {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected {
				ID:ID.clone(),
				Root:Root.clone(),
				Kind,
			});

			self.Publish();

			let _ = Reply.send(Err(Error::Fn(
				"Derivation.Session",
				"session is shut down",
			)));

			return;
		};

		let Task_Engine = self.Engine.clone();

		let Task_ID = ID.clone();

		let Task_Root = Root.clone();

		let Future = async move {
			tokio::task::spawn_blocking(move || {
				Run_Work(&Task_Engine, &Task_ID, &Task_Root, Kind)
			})
			.await
			.map_err(|Why| {
				Error::Fn(
					"Derivation.Session",
					format!("derivation worker failed: {Why}"),
				)
			})?
		};

		let Handle =
			match Operations.try_submit_timeout(Future, self.Options.Timeout) {
				Ok(Handle) => Handle,

				Err(SubmitError::Overloaded(_)) => {
					self.Counters.Rejected += 1;

					out.push(Event::Rejected {
						ID:ID.clone(),
						Root:Root.clone(),
						Kind,
					});

					self.Publish();

					let _ = Reply.send(Err(Error::Fn(
						"Derivation.Session",
						format!(
							"derivation session is at capacity ({} in flight); \
						 retry later",
							self.Options.Max_In_Flight
						),
					)));

					return;
				},

				Err(SubmitError::Closed(_)) => {
					self.Counters.Rejected += 1;

					out.push(Event::Rejected { ID, Root, Kind });

					self.Publish();

					let _ = Reply.send(Err(Error::Fn(
						"Derivation.Session",
						"session is shut down",
					)));

					return;
				},
			};

		let Op = Handle.key();

		// The session tracks settlement by RequestKey; detaching keeps the
		// operation running for the proactor without an armed caller handle.
		Handle.detach();

		self.In_Flight.insert(
			Key,
			Flight {
				Op,
				Generation:self.Generation,
				Kind,
				ID:ID.clone(),
				Root:Root.clone(),
				Waiters:vec![Reply],
			},
		);

		self.Counters.Submitted += 1;

		out.push(Event::Started { Op, ID, Root, Kind });

		self.Publish();
	}

	/// Cancel every live flight in the runtime and reply to its waiters.
	fn Supersede(
		&mut self,
		Reason:&str,
		Outcome:Record_Kind,
		out:&mut Outbox<Event>,
	) -> usize {
		let Flights:Vec<Flight> =
			self.In_Flight.drain().map(|(_, Flight)| Flight).collect();

		let Count = Flights.len();

		for Flight in Flights {
			self.Counters.Invalidated += 1;

			self.Record(Record {
				Op:Flight.Op,
				ID:Flight.ID.clone(),
				Root:Flight.Root,
				Kind:Flight.Kind,
				Generation:Flight.Generation,
				Outcome,
				Message:Some(Reason.to_string()),
			});

			for Waiter in Flight.Waiters {
				let _ =
					Waiter.send(Err(Error::Fn("Derivation.Session", Reason)));
			}

			if let Some(Operations) = self.Operations.clone() {
				if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
					Runtime.spawn(async move {
						let _ = Operations.cancel(Flight.Op).await;
					});
				}
			}
		}

		Count
	}
}

impl ReactorTrait for Owner {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message:Command, out:&mut Outbox<Event>) {
		match Message {
			Command::Run { ID, Root, Kind, Reply } => {
				self.Run(ID, Root, Kind, Reply, out);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				let Some(Flight) = self.Take_Flight(Op) else {
					self.Stale_Completion(Op, out);

					return;
				};

				if Flight.Generation != self.Generation {
					self.Stale_Completion(Op, out);

					return;
				}

				self.Settle(Op, Flight, Outcome, out);
			},

			Command::Invalidate { Reply } => {
				self.Generation += 1;

				self.Engine.Machine().Invalidate();

				let Superseded = self.Supersede(
					"derivation request superseded by invalidation",
					Record_Kind::Invalidated,
					out,
				);

				out.push(Event::Invalidated {
					Generation:self.Generation,
					Superseded,
				});

				self.Publish();

				let _ = Reply.send(self.Generation);
			},

			Command::Cancel { Op, Reply } => {
				let Some(Operations) = self.Operations.clone() else {
					let _ = Reply.send(false);

					return;
				};

				match tokio::runtime::Handle::try_current() {
					Ok(Runtime) => {
						Runtime.spawn(async move {
							let Won = Operations.cancel(Op).await;

							let _ = Reply.send(Won);
						});
					},

					Err(_) => {
						let _ = Reply.send(false);
					},
				}
			},

			Command::Cancel_All { Reply } => {
				let Some(Operations) = self.Operations.clone() else {
					let _ = Reply.send(0);

					return;
				};

				match tokio::runtime::Handle::try_current() {
					Ok(Runtime) => {
						Runtime.spawn(async move {
							let Count = Operations.cancel_all().await;

							let _ = Reply.send(Count);
						});
					},

					Err(_) => {
						let _ = Reply.send(0);
					},
				}
			},

			Command::Shutdown => {
				if self.Closed {
					return;
				}

				self.Closed = true;

				self.Generation += 1;

				let Cancelled = self.Supersede(
					"derivation session is shutting down",
					Record_Kind::Invalidated,
					out,
				);

				// Drop the runtime handle and the forwarding proactor so the
				// completion mailbox closes and the forward task ends.
				self.Operations.take();

				if let Some(Task) = self.Forward_Task.take() {
					Task.abort();
				}

				// Release the stored self-handle clone; the last external
				// handle already dropped before sending Shutdown.
				let Own = Slot_Lock(&self.Actor_Slot).take();

				drop(Own);

				out.push(Event::Shutdown { Cancelled });

				self.Publish();
			},
		}
	}
}

/// Cheap cloneable handle to one running derivation session.
#[derive(Clone)]
pub struct Handle {
	Inner:Arc<Handle_Inner>,
}

struct Handle_Inner {
	Actor:ReactorHandle<Command>,

	View:Latest<Arc<Snapshot>>,
}

impl Drop for Handle_Inner {
	fn drop(&mut self) {
		if self.Actor.is_closed() {
			return;
		}

		match tokio::runtime::Handle::try_current() {
			Ok(Runtime) => {
				let Actor = self.Actor.clone();

				Runtime.spawn(async move {
					let _ = Actor.send(Command::Shutdown).await;
				});
			},

			Err(_) => {
				let _ = self.Actor.try_send(Command::Shutdown);
			},
		}
	}
}

impl Handle {
	/// The newest published session snapshot (lock-free, never awaits).
	pub fn Snapshot(&self) -> Snapshot {
		let View = self.Inner.View.borrow();

		(**View).clone()
	}

	/// Whether the session command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }

	async fn Run(
		&self,
		ID:String,
		Root:PathBuf,
		Kind:Kind,
	) -> Result<Reply, Error> {
		let (Reply_Tx, Reply_Rx) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Run { ID, Root, Kind, Reply:Reply_Tx })
			.await
			.map_err(|_| {
				Error::Fn("Derivation.Session", "session is closed")
			})?;

		Reply_Rx.await.map_err(|_| {
			Error::Fn("Derivation.Session", "session dropped the request")
		})?
	}

	/// Derive one catalog id at `Root` and return its certificate.
	///
	/// # Errors
	///
	/// Returns the domain error, an unknown-id error, the cancellation/timeout
	/// message or a shutdown/capacity refusal.
	pub async fn Derive(
		&self,
		ID:impl Into<String>,
		Root:impl Into<PathBuf>,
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
		ID:impl Into<String>,
		Root:impl Into<PathBuf>,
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
		ID:impl Into<String>,
		Root:impl Into<PathBuf>,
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
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Invalidate { Reply })
			.await
			.map_err(|_| String::from("derivation session is closed"))?;

		Response
			.await
			.map_err(|_| String::from("derivation session dropped the request"))
	}

	/// Cancel one live operation by its generational key.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel(&self, Op:RequestKey) -> Result<bool, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Cancel { Op, Reply })
			.await
			.map_err(|_| String::from("derivation session is closed"))?;

		Response
			.await
			.map_err(|_| String::from("derivation session dropped the request"))
	}

	/// Cancel every live operation.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel_All(&self) -> Result<usize, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Cancel_All { Reply })
			.await
			.map_err(|_| String::from("derivation session is closed"))?;

		Response
			.await
			.map_err(|_| String::from("derivation session dropped the request"))
	}
}

/// Spawn one derivation session over the shared catalog machine.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start(
	Options:Options,
	Sink:impl FnMut(Event) + Send + 'static,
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
	Options:Options,
	Machine:Arc<Machine>,
	Sink:impl FnMut(Event) + Send + 'static,
) -> Handle {
	Launch(Options, Engine::Owned(Machine), Sink)
}

fn Launch(
	Options:Options,
	Engine:Engine,
	Sink:impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View:Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation:0,
		In_Flight:0,
		Closed:false,
		Max_In_Flight:Options.Max_In_Flight,
		Counters:Counters::default(),
		Ledger:Vec::new(),
		Ledger_Dropped:0,
		Runtime:None,
	}));

	let Slot:Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) = spawn_operations::<Reply, Error, Forward, _>(
		Forward,
		Options.Completion_Capacity,
		Options.Max_In_Flight,
		move |Completion| {
			let Target = Slot_Lock(&Slot_For_Sink).clone();

			let Some(Actor) = Target else {
				return;
			};

			let Retry = Actor.clone();

			match Actor.try_send(Command::Completed(Completion)) {
				Ok(()) => {},

				Err(tokio::sync::mpsc::error::TrySendError::Full(Pending)) => {
					// At most `Max_In_Flight` completions can need this
					// bounded fallback: each in-flight operation settles
					// exactly once.
					if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
						Runtime.spawn(async move {
							let _ = Retry.send(Pending).await;
						});
					}
				},

				Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {},
			}
		},
	);

	let (Actor, _Runner) = spawn(
		Owner {
			Options:Options.clone(),
			Engine,
			Operations:Some(Operations),
			Forward_Task:Some(Forward_Task),
			Actor_Slot:Arc::clone(&Slot),
			View:View.clone(),
			In_Flight:HashMap::new(),
			Generation:0,
			Ledger:Ring::new(Options.Ledger),
			Counters:Counters::default(),
			Closed:false,
		},
		Options.Capacity,
		Sink,
	);

	*Slot_Lock(&Slot) = Some(Actor.clone());

	Handle { Inner:Arc::new(Handle_Inner { Actor, View }) }
}

/// Environment switch for the opt-in derivation session.
pub const Gate_Env:&str = "LAND_REACTOR_DERIVATIONS";

/// Whether the opt-in derivation session is requested
/// (`LAND_REACTOR_DERIVATIONS` truthy: `1`, `true`, `on`, `yes` or `enabled`).
/// Off by default, so the synchronous `Catalog` helpers stay the default path.
pub fn Requested() -> bool {
	std::env::var(Gate_Env).ok().is_some_and(|Value| {
		matches!(
			Value.trim().to_ascii_lowercase().as_str(),
			"1" | "true" | "on" | "yes" | "enabled"
		)
	})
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

		let (First_Tx, First_Rx) = oneshot::channel();

		let (Second_Tx, Second_Rx) = oneshot::channel();

		// Both commands are queued before the actor runs, so the actor drains
		// them in one batch: the first admits the operation and the second
		// joins it before the blocking task can settle.
		Handle
			.Inner
			.Actor
			.try_send(Command::Run {
				ID:String::from("tools.build-config"),
				Root:Root(),
				Kind:Kind::Derive,
				Reply:First_Tx,
			})
			.expect("enqueue first");

		Handle
			.Inner
			.Actor
			.try_send(Command::Run {
				ID:String::from("tools.build-config"),
				Root:Root(),
				Kind:Kind::Derive,
				Reply:Second_Tx,
			})
			.expect("enqueue second");

		let First = First_Rx.await.expect("first reply").expect("first derive");

		let Second =
			Second_Rx.await.expect("second reply").expect("second derive");

		assert_eq!(First.Key, Second.Key, "both callers share one outcome");

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		assert_eq!(View.Counters.Completed, 1);

		assert_eq!(View.In_Flight, 0);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Outcome, Record_Kind::Completed);

		assert_eq!(View.Ledger[0].Kind, Kind::Derive);

		assert_eq!(View.Ledger[0].ID, "tools.build-config");
	}

	#[tokio::test]
	async fn Invalidate_Supersedes_Queued_Derive_And_Late_Result_Is_Stale() {
		let Handle = Owned();

		let (Run_Tx, Run_Rx) = oneshot::channel();

		let (Invalidate_Tx, Invalidate_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::Run {
				ID:String::from("tools.build-config"),
				Root:Root(),
				Kind:Kind::Derive,
				Reply:Run_Tx,
			})
			.expect("enqueue run");

		Handle
			.Inner
			.Actor
			.try_send(Command::Invalidate { Reply:Invalidate_Tx })
			.expect("enqueue invalidate");

		let Refused = Run_Rx
			.await
			.expect("run reply")
			.expect_err("invalidate must supersede the in-flight request");

		assert_eq!(Refused.Domain, "Derivation.Session");

		assert!(Refused.Message.contains("superseded"), "{}", Refused.Message);

		assert_eq!(Invalidate_Rx.await.expect("invalidate reply"), 1);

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
	}
}

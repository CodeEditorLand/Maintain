//! # Facts::Proactor: completion-driven, cancellable fact verification and regeneration
//!
//! ## Contract
//!
//! - One single-owner `Reactor` session owns the in-flight table, generation,
//!   counters, bounded outcome ledger and `Latest<Arc<Snapshot>>` view. Readers
//!   call `Handle::Snapshot()` (lock-free); writers call the async `Handle`
//!   methods, which map 1:1 to typed `Command`s and await a typed reply.
//! - `Handle::Ensure(Root)` captures the effective policy on the caller's
//!   thread (`LAND_FACTS_MODE`, `Facts::Read_Only`); `Handle::Check(Root)` is
//!   always read-only; `Handle::Ensure_Policy(Root, Policy)` names it directly.
//!   The worker runs the existing `Facts::Ensure::Auto_With_Mode` /
//!   `Auto_Cancellable` protocol, so default `Ensure::Auto`/`Check` behavior is
//!   unchanged and there is exactly one freshness/regeneration implementation.
//! - Single-flight: the caller computes a cheap snapshot digest (manifest
//!   bytes, or `missing`) off the actor loop; `Ensure`/`Check`/`Policy`
//!   requests with the same `(Root, Snapshot, Policy)` key share one in-flight
//!   operation and one reply. Different keys or policies never share work.
//! - Every admitted operation is a `Reactor::Operation::Operations` entry with
//!   a generational `RequestKey`, a total deadline (`Options::Timeout`) and
//!   bounded in-flight permits (`Options::Max_In_Flight`). Admission never
//!   waits: `try_submit_timeout` returns `Overloaded` (counted + typed reply)
//!   when every permit is held. The worker is `spawn_blocking`, never the actor
//!   task.
//! - Cancellation: `Cancel`/`Cancel_All`/`Invalidate`/handle drop settle live
//!   operations as `Cancelled`; dropping the worker future sets a cooperative
//!   flag that `Facts::Rest::Run_Cancellable` observes (kills the child) and
//!   that `Ensure::Auto_Cancellable` checks around lock waits and the pre/post
//!   verification. CPU-bound verification itself is not preempted; its late
//!   result is discarded.
//! - Stale results: `Invalidate` increments the session generation, removes
//!   every in-flight entry, replies to their waiters and cancels the
//!   operations; a completion whose operation key is no longer live, or whose
//!   entry generation differs, is recorded as `Stale` and never applied.
//! - Outcomes are a closed vocabulary (`Record_Kind` + `Record.Message`) and
//!   every settlement is appended to a `Ring` bounded by `Options::Ledger`
//!   (evictions counted in `Ledger_Dropped`); counters cover submitted,
//!   coalesced, completed, failed, cancelled, timed out, rejected, stale and
//!   invalidated. Events mirror transitions through the actor `Outbox`.
//! - Shutdown: the last external `Handle` sends `Shutdown`; the session cancels
//!   in-flight work, replies to waiters, drops its `Operations` handle, aborts
//!   the forwarding proactor and releases its own mailbox clone so the actor
//!   task drains and ends. `Drop` uses `try_current()` and never panics.
//!
//! ## Limits
//!
//! - `Start`/`Start_With` require a Tokio runtime context (they spawn the actor
//!   and the forwarding proactor); they panic otherwise, exactly like
//!   `Actor::spawn`. `Snapshot()` and `is_closed()` need no runtime.
//! - The snapshot digest is advisory: it is the manifest bytes at request time.
//!   Two requests racing a generator commit may use different keys and run two
//!   operations; the existing in-process mutex and cross-process
//!   `Target/Facts.lock` still serialize regeneration and re-verify.
//! - A cancelled blocking worker may finish its current verification hash after
//!   the caller has already received the cancellation; the cooperative flag
//!   stops `Rest Fact` and lock waits, not an in-progress `FactSnapshot` hash.
//!   The completion of that worker is dropped by `Operations`.
//! - The ledger stores bounded clones of the final outcome summary, not the
//!   full `Report.Problems`; callers that need the full report await the reply.
//! - Dropping the last `Handle` outside a Tokio runtime sends `Shutdown` with
//!   `try_send` (best effort); if the mailbox is full the actor drains the
//!   queued commands and ends when the runtime is torn down.

// Canonical FactsOptions Container kind (`Body = Options`).
Carrier::Define_Container_Kind!(
	OptionsKind,

	"FactsOptions",

	Options,

	Columns = [
		"Capacity",

		"Completion_Capacity",

		"Max_In_Flight",

		"Timeout",

		"Ledger"
	]
);

/// Canonical Container row for one Options.
pub type OptionsContainer = Carrier::Row<OptionsKind>;

impl Options {

	/// Wraps this Options row as one canonical Container row.
	pub fn As_Container(&self) -> OptionsContainer {
		OptionsContainer::From_Body(
			format!("FactsOptions:{}", self.Capacity),

			self.clone(),
		)
	}
}

// Canonical FactsCounters Container kind (`Body = Counters`).
Carrier::Define_Container_Kind!(
	CountersKind,

	"FactsCounters",

	Counters,

	Columns = [
		"Submitted",

		"Coalesced",

		"Completed",

		"Failed",

		"Cancelled",

		"Timed_Out",

		"Rejected",

		"Stale",

		"Invalidated"
	]
);

/// Canonical Container row for one Counters.
pub type CountersContainer = Carrier::Row<CountersKind>;

impl Counters {

	/// Wraps this Counters row as one canonical Container row.
	pub fn As_Container(&self) -> CountersContainer {
		CountersContainer::From_Body(
			format!("FactsCounters:{}", self.Submitted),

			self.clone(),
		)
	}
}

/// Validates one Record row: Snapshot is required.
pub fn Validate_Record(Body: &Record) -> Result<(), String> {

	if Body.Snapshot.trim().is_empty() {
		return Err(String::from("FactsRecord: Snapshot is required"));
	}

	Ok(())
}

// Canonical FactsRecord Container kind (`Body = Record`).
Carrier::Define_Container_Kind!(
	RecordKind,

	"FactsRecord",

	Record,

	Columns = [
		"Op",

		"Root",

		"Snapshot",

		"Policy",

		"Generation",

		"Kind",

		"Regenerated",

		"Message"
	],

	Validate = Validate_Record
);

/// Canonical Container row for one Record.
pub type RecordContainer = Carrier::Row<RecordKind>;

impl Record {

	/// Wraps this Record row as one canonical Container row.
	pub fn As_Container(&self) -> RecordContainer {
		RecordContainer::From_Body(
			format!("FactsRecord:{}", self.Snapshot),

			self.clone(),
		)
	}
}

// Canonical FactsSnapshot Container kind (`Body = Snapshot`).
Carrier::Define_Container_Kind!(
	SnapshotKind,

	"FactsSnapshot",

	Snapshot,

	Columns = [
		"Generation",

		"In_Flight",

		"Closed",

		"Max_In_Flight",

		"Counters",

		"Ledger",

		"Ledger_Dropped",

		"Runtime"
	]
);

/// Canonical Container row for one Snapshot.
pub type SnapshotContainer = Carrier::Row<SnapshotKind>;

impl Snapshot {

	/// Wraps this Snapshot row as one canonical Container row.
	pub fn As_Container(&self) -> SnapshotContainer {
		SnapshotContainer::From_Body(
			format!("FactsSnapshot:{}", self.Generation),

			self.clone(),
		)
	}
}

// Canonical FactsHandle Container kind (`Body = Handle`).
Carrier::Define_Container_Kind!(
	HandleKind,

	"FactsHandle",

	Handle,

	Columns = ["Inner"]
);

/// Canonical Container row for one Handle.
pub type HandleContainer = Carrier::Row<HandleKind>;

impl Handle {

	/// Wraps this Handle row as one canonical Container row.
	pub fn As_Container(&self) -> HandleContainer {
		HandleContainer::From_Body(String::from("FactsHandle"), self.clone())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use bbtree::unsync::BBTreeMap;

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

use tokio::sync::oneshot;

/// The reply type of one facts operation (the existing `Ensure::Outcome`).
pub type Report = crate::Ensure::Outcome;

/// Effective facts policy captured on the caller's thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Policy {

	/// Verify; regenerate stale facts through `Rest Fact` under the facts lock.
	Auto,

	/// Verify only; refuse stale facts with the regeneration instruction.
	Check,

	/// Skip verification and regeneration; return the synthetic fresh report.
	Off,
}

impl Policy {

	/// The caller's effective policy: `Facts::Read_Only` forces `Check`,
	/// otherwise `LAND_FACTS_MODE` (`auto` default, `check`, `off`).
	pub fn Current() -> Self {
		match crate::Ensure::Effective_Mode().as_str() {
			"off" => Policy::Off,

			"check" => Policy::Check,

			_ => Policy::Auto,
		}
	}
}

/// Bounds and deadline of one facts proactor.
#[derive(Clone, Debug)]
pub struct Options {

	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum admitted operations holding a permit (clamped `1..=64`).
	pub Max_In_Flight: usize,

	/// Total deadline of one operation, including lock wait and regeneration.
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

			Max_In_Flight: 2,

			Timeout: Duration::from_secs(3600),

			Ledger: 32,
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
	pub Submitted: u64,

	/// Duplicate requests that joined an existing in-flight operation.
	pub Coalesced: u64,

	/// Operations settled `Completed(Ok(_))`.
	pub Completed: u64,

	/// Operations settled with a refusal (`Completed(Err)`, `Failed`,
	/// `Degraded`).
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

	/// The operation returned `Ok(Ensure::Outcome)`.
	Completed,

	/// The operation returned an error or a panicking worker.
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

	pub Root: PathBuf,

	pub Snapshot: String,

	pub Policy: Policy,

	/// Session generation the operation was admitted under.
	pub Generation: u64,

	pub Kind: Record_Kind,

	/// Whether this operation ran `Rest Fact` (only `Completed` rows can).
	pub Regenerated: bool,

	/// The refusal/cancellation message, when the row is not a success.
	pub Message: Option<String>,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {

	Started {
		Op: RequestKey,

		Root: PathBuf,

		Snapshot: String,

		Policy: Policy,
	},

	Coalesced {
		Root: PathBuf,

		Snapshot: String,

		Policy: Policy,
	},

	Settled {
		Op: RequestKey,

		Kind: Record_Kind,

		Regenerated: bool,

		Message: Option<String>,
	},

	Stale {
		Op: RequestKey,
	},

	Rejected {
		Root: PathBuf,

		Snapshot: String,

		Policy: Policy,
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

/// Typed commands accepted by the session actor.
pub enum Command {

	Ensure {
		Root: PathBuf,

		Snapshot: String,

		Policy: Policy,

		Reply: oneshot::Sender<Result<Report, String>>,
	},

	Invalidate {
		Reply: oneshot::Sender<u64>,
	},

	Cancel {
		Op: RequestKey,

		Reply: oneshot::Sender<bool>,
	},

	Cancel_All {
		Reply: oneshot::Sender<usize>,
	},

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<Report, String>),

	/// Internal graceful shutdown sent by the last external handle.
	Shutdown,
}

/// One in-flight operation plus every caller coalesced onto it.
struct Flight {

	Op: RequestKey,

	Generation: u64,

	Policy: Policy,

	Root: PathBuf,

	Snapshot: String,

	Waiters: Vec<oneshot::Sender<Result<Report, String>>>,
}

type Flight_Key = (PathBuf, String, Policy);

type Actor_Slot = Arc<Mutex<Option<ReactorHandle<Command>>>>;

fn Slot_Lock(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {

	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

/// Sets the worker's cooperative cancel flag when the operation future is
/// dropped (cancellation, timeout or runtime teardown).
struct Cancel_Guard(Arc<AtomicBool>);

impl Drop for Cancel_Guard {

	fn drop(&mut self) { self.0.store(true, Ordering::Relaxed); }
}

/// Forwards `Operations` completions into the session actor's bounded mailbox.
struct Forward;

impl ProactorTrait for Forward {

	type Completion = Completion<Report, String>;

	type Event = Completion<Report, String>;

	fn completed(
		&mut self,

		Completion: Self::Completion,

		out: &mut Outbox<Self::Event>,
	) {
		out.push(Completion);
	}
}

/// Semantic store digest used as the single-flight key: the sealed family and
/// Rest Fact table digests through one read-only snapshot, never file size or
/// modification time. Read in the caller's task (never in the actor loop); the
/// key stays advisory because the facts lock still serializes regeneration.
fn Snapshot_Digest(Root: &Path) -> String { crate::Check::Store_Digest(Root) }

/// The worker body: run the existing ensure protocol with the captured policy
/// and the cooperative cancel flag.
fn Run_Work(
	Root: &Path,

	Policy: Policy,

	Cancel: &AtomicBool,
) -> Result<Report, String> {

	match Policy {
		Policy::Auto => crate::Ensure::Auto_Cancellable(Root, "auto", Cancel),

		Policy::Check => crate::Ensure::Auto_Cancellable(Root, "check", Cancel),

		Policy::Off => crate::Ensure::Auto_With_Mode(Root, "off"),
	}
}

/// The single owner of facts session state.
struct Session {

	Options: Options,

	Operations: Option<Operations<Report, String>>,

	Forward_Task: Option<tokio::task::JoinHandle<()>>,

	Actor_Slot: Actor_Slot,

	View: Latest<Arc<Snapshot>>,

	In_Flight: BBTreeMap<Flight_Key, Flight>,

	Generation: u64,

	Ledger: Ring<Record>,

	Counters: Counters,

	Closed: bool,
}

impl Session {

	/// Publish a fresh immutable view after every state transition.
	fn Publish(&self) {
		let Snapshot = Snapshot {
			Generation: self.Generation,

			In_Flight: self.In_Flight.len(),

			Closed: self.Closed,

			Max_In_Flight: self.Options.Max_In_Flight,

			Counters: self.Counters,

			Ledger: self.Ledger.iter().cloned().collect(),

			Ledger_Dropped: self.Ledger.dropped(),

			Runtime: self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}

	/// Append one row to the bounded outcome ledger.
	fn Record(&mut self, Record: Record) { let _ = self.Ledger.push(Record); }

	/// Remove the live flight owning `Op`, if any.
	fn Take_Flight(&mut self, Op: RequestKey) -> Option<(Flight_Key, Flight)> {
		let Key = self
			.In_Flight
			.iter()
			.find_map(|(Key, Flight)| (Flight.Op == Op).then(|| Key.clone()))?;

		let Flight = self.In_Flight.remove(&Key)?;

		Some((Key, Flight))
	}

	/// Record a completion that no live flight (or no live generation) owns.
	fn Stale_Completion(&mut self, Op: RequestKey, out: &mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record(Record {
			Op,
			Root: PathBuf::new(),
			Snapshot: String::new(),
			Policy: Policy::Auto,
			Generation: self.Generation,
			Kind: Record_Kind::Stale,
			Regenerated: false,
			Message: Some(String::from(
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

		Op: RequestKey,

		Flight: Flight,

		Outcome: Operation_Outcome<Report, String>,

		out: &mut Outbox<Event>,
	) {
		let (Kind, Regenerated, Reply) = match Outcome {
			Operation_Outcome::Completed(Value) => {
				let Regenerated = Value.Regenerated;

				(Record_Kind::Completed, Regenerated, Ok(Value))
			},

			Operation_Outcome::Failed(Message)

			| Operation_Outcome::Degraded(Message) => {
				(Record_Kind::Failed, false, Err(Message))
			},

			Operation_Outcome::Cancelled => {
				(
					Record_Kind::Cancelled,

					false,

					Err(String::from("facts request was cancelled")),
				)
			},

			Operation_Outcome::TimedOut => {
				(
					Record_Kind::Timed_Out,

					false,

					Err(format!(
						"facts request exceeded the {:?} deadline",

						self.Options.Timeout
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

		let Message = Reply.as_ref().err().cloned();

		self.Record(Record {
			Op,
			Root: Flight.Root,
			Snapshot: Flight.Snapshot,
			Policy: Flight.Policy,
			Generation: Flight.Generation,
			Kind,
			Regenerated,
			Message: Message.clone(),
		});

		out.push(Event::Settled { Op, Kind, Regenerated, Message });

		for Waiter in Flight.Waiters {
			let _ = Waiter.send(Reply.clone());
		}

		self.Publish();
	}

	/// Admit one request or coalesce it onto the live flight for its key.
	fn Ensure(
		&mut self,

		Root: PathBuf,

		Snapshot: String,

		Policy: Policy,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ =
				Reply.send(Err(String::from("facts proactor is shut down")));

			return;
		}

		let Key = (Root.clone(), Snapshot.clone(), Policy);

		if let Some(Flight) = self.In_Flight.get_mut(&Key) {
			Flight.Waiters.push(Reply);

			self.Counters.Coalesced += 1;

			out.push(Event::Coalesced { Root, Snapshot, Policy });

			self.Publish();

			return;
		}

		let Some(Operations) = self.Operations.as_ref() else {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Root, Snapshot, Policy });

			self.Publish();

			let _ =
				Reply.send(Err(String::from("facts proactor is shut down")));

			return;
		};

		let Task_Root = Root.clone();

		let Task_Cancel = Arc::new(AtomicBool::new(false));

		let Worker_Cancel = Arc::clone(&Task_Cancel);

		let Guard = Cancel_Guard(Task_Cancel);

		let Future = async move {
			let _Guard = Guard;

			let Task = Hosted::Execution::Spawn::Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,

				move || Run_Work(&Task_Root, Policy, &Worker_Cancel),
			)
			.await;

			Task.await.map_err(|Why| format!("facts worker failed: {Why}"))?
		};

		let Handle =
			match Operations.try_submit_timeout(Future, self.Options.Timeout) {
				Ok(Handle) => Handle,

				Err(SubmitError::Overloaded(_)) => {
					self.Counters.Rejected += 1;

					out.push(Event::Rejected {
						Root: Root.clone(),
						Snapshot: Snapshot.clone(),
						Policy,
					});

					self.Publish();

					let _ = Reply.send(Err(format!(
						"facts proactor is at capacity ({} in flight); retry \
					 later",
						self.Options.Max_In_Flight
					)));

					return;
				},

				Err(SubmitError::Closed(_)) => {
					self.Counters.Rejected += 1;

					out.push(Event::Rejected { Root, Snapshot, Policy });

					self.Publish();

					let _ = Reply
						.send(Err(String::from("facts proactor is shut down")));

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
				Generation: self.Generation,
				Policy,
				Root: Root.clone(),
				Snapshot: Snapshot.clone(),
				Waiters: vec![Reply],
			},
		);

		self.Counters.Submitted += 1;

		out.push(Event::Started { Op, Root, Snapshot, Policy });

		self.Publish();
	}

	/// Cancel every live flight in the runtime and reply to its waiters.
	fn Supersede(
		&mut self,

		Reason: &str,

		Kind: Record_Kind,

		out: &mut Outbox<Event>,
	) -> usize {
		let Flights: Vec<Flight> = std::mem::take(&mut self.In_Flight)
			.into_iter()
			.map(|(_, Flight)| Flight)
			.collect();

		let Count = Flights.len();

		for Flight in Flights {
			self.Counters.Invalidated += 1;

			self.Record(Record {
				Op: Flight.Op,
				Root: Flight.Root,
				Snapshot: Flight.Snapshot,
				Policy: Flight.Policy,
				Generation: Flight.Generation,
				Kind,
				Regenerated: false,
				Message: Some(Reason.to_string()),
			});

			for Waiter in Flight.Waiters {
				let _ = Waiter.send(Err(Reason.to_string()));
			}

			if let Some(Operations) = self.Operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,

					async move {
						let _ = Operations.cancel(Flight.Op).await;
					},
				);
			}
		}

		Count
	}
}

impl ReactorTrait for Session {

	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Ensure { Root, Snapshot, Policy, Reply } => {
				self.Ensure(Root, Snapshot, Policy, Reply, out);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				let Some((_Key, Flight)) = self.Take_Flight(Op) else {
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

				let Superseded = self.Supersede(
					"superseded by invalidation",

					Record_Kind::Invalidated,

					out,
				);

				crate::Check::Invalidate();

				out.push(Event::Invalidated {
					Generation: self.Generation,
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

				if Hosted::Execution::Runtime::Available() {
					let _ = Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,

						async move {
							let _ = Reply.send(Operations.cancel(Op).await);
						},
					);
				} else {
					let _ = Reply.send(false);
				}
			},

			Command::Cancel_All { Reply } => {
				let Some(Operations) = self.Operations.clone() else {
					let _ = Reply.send(0);

					return;
				};

				if Hosted::Execution::Runtime::Available() {
					let _ = Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,

						async move {
							let _ = Reply.send(Operations.cancel_all().await);
						},
					);
				} else {
					let _ = Reply.send(0);
				}
			},

			Command::Shutdown => {
				if self.Closed {
					return;
				}

				self.Closed = true;

				self.Generation += 1;

				let Cancelled = self.Supersede(
					"facts proactor is shutting down",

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

/// Cheap cloneable handle to one running facts session.
#[derive(Clone)]
pub struct Handle {

	Inner: Arc<Handle_Inner>,
}

struct Handle_Inner {

	Actor: ReactorHandle<Command>,

	View: Latest<Arc<Snapshot>>,
}

impl Drop for Handle_Inner {

	fn drop(&mut self) {
		if self.Actor.is_closed() {
			return;
		}

		let Actor = self.Actor.clone();

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,

				async move {
					let _ = Actor.send(Command::Shutdown).await;
				},
			);
		} else {
			let _ = self.Actor.try_send(Command::Shutdown);
		}
	}
}

impl Handle {

	/// The newest published session snapshot (lock-free, never awaits).
	pub fn Snapshot(&self) -> Snapshot { (**self.Inner.View.borrow()).clone() }

	/// Whether the session command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }

	/// Ensure facts using the caller's effective policy (`Policy::Current()`).
	///
	/// # Errors
	///
	/// Returns the freshness/regeneration refusal, the cancellation or timeout
	/// message, or a shutdown/capacity refusal.
	pub async fn Ensure(
		&self,

		Root: impl Into<PathBuf>,
	) -> Result<Report, String> {
		self.Ensure_Policy(Root, Policy::Current()).await
	}

	/// Verify facts read-only; never writes and never runs `Rest Fact`.
	///
	/// # Errors
	///
	/// Returns the stale-facts instruction, the cancellation/timeout message or
	/// a shutdown/capacity refusal.
	pub async fn Check(
		&self,

		Root: impl Into<PathBuf>,
	) -> Result<Report, String> {
		self.Ensure_Policy(Root, Policy::Check).await
	}

	/// Ensure facts with an explicit policy.
	///
	/// # Errors
	///
	/// Returns the policy's refusal, the cancellation/timeout message or a
	/// shutdown/capacity refusal.
	pub async fn Ensure_Policy(
		&self,

		Root: impl Into<PathBuf>,

		Policy: Policy,
	) -> Result<Report, String> {
		let Root = Root.into();

		let Snapshot = Snapshot_Digest(&Root);

		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Ensure { Root, Snapshot, Policy, Reply })
			.await
			.map_err(|_| String::from("facts proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("facts proactor dropped the request"))?
	}

	/// Drop memoized freshness, supersede every in-flight operation and return
	/// the new session generation.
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
			.map_err(|_| String::from("facts proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("facts proactor dropped the request"))
	}

	/// Cancel one live operation by its generational key.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel(&self, Op: RequestKey) -> Result<bool, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Cancel { Op, Reply })
			.await
			.map_err(|_| String::from("facts proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("facts proactor dropped the request"))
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
			.map_err(|_| String::from("facts proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("facts proactor dropped the request"))
	}
}

/// Spawn one facts proactor on the current Tokio runtime.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start(
	Options: Options,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {

	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,
		In_Flight: 0,
		Closed: false,
		Max_In_Flight: Options.Max_In_Flight,
		Counters: Counters::default(),
		Ledger: Vec::new(),
		Ledger_Dropped: 0,
		Runtime: None,
	}));

	let Slot: Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) =
		spawn_operations::<Report, String, Forward, _>(
			Forward,

			Options.Completion_Capacity,

			Options.Max_In_Flight,

			move |Completion| {
				let Some(Actor) = Slot_Lock(&Slot_For_Sink).clone() else {
					return;
				};

				let Retry = Actor.clone();

				match Actor.try_send(Command::Completed(Completion)) {
					Ok(()) => {},

					Err(tokio::sync::mpsc::error::TrySendError::Full(
						Pending,
					)) => {
						// At most `Max_In_Flight` completions can need this
						// bounded fallback: each in-flight operation settles
						// exactly once.
						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,

							async move {
								let _ = Retry.send(Pending).await;
							},
						);
					},

					Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
					},
				}
			},
		);

	let (Actor, _Runner) = spawn(
		Session {
			Options: Options.clone(),
			Operations: Some(Operations),
			Forward_Task: Some(Forward_Task),
			Actor_Slot: Arc::clone(&Slot),
			View: View.clone(),
			In_Flight: BBTreeMap::new(),
			Generation: 0,
			Ledger: Ring::new(Options.Ledger),
			Counters: Counters::default(),
			Closed: false,
		},

		Options.Capacity,

		Sink,
	);

	*Slot_Lock(&Slot) = Some(Actor.clone());

	Handle { Inner: Arc::new(Handle_Inner { Actor, View }) }
}

/// Environment switch for the opt-in facts proactor.
pub const Gate_Env: &str = "LAND_REACTOR_FACTS";

/// Whether the opt-in facts proactor is requested (`LAND_REACTOR_FACTS`
/// truthy: `1`, `true`, `on`, `yes` or `enabled`). Off by default, so
/// `Facts::Ensure::Auto` stays the default path.
pub fn Requested() -> bool {

	Hosted::Environment::Read::String(Gate_Env)
		.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}

/// Ensure facts through a fresh proactor session on a current-thread runtime,
/// for synchronous callers such as the build driver
/// (`Facts::Ensure::Auto_Gated`).
///
/// Falls back to `Facts::Ensure::Auto` when already inside a Tokio runtime (a
/// blocking runtime cannot be started from inside one) or when the runtime
/// cannot be built.
pub fn Ensure_Sync(Root: &Path) -> Result<Report, String> {

	if Hosted::Execution::Runtime::Available() {
		return crate::Ensure::Auto(Root);
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return crate::Ensure::Auto(Root),
	};

	Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
		let Handle = Start(Options::default(), |_| {});

		Handle.Ensure(Root).await
	})
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[tokio::test]
	async fn Invalidate_Supersedes_In_Flight_And_Late_Completion_Is_Stale() {
		let Root =
			TestSupport::Scratch::Dir::Fn("land-facts-proactor-unit", "root");

		let Handle = Start(
			Options {
				Capacity: 8,
				Completion_Capacity: 8,
				Max_In_Flight: 2,
				Timeout: Duration::from_secs(30),
				Ledger: 8,
			},

			|_| {},
		);

		let (First_Tx, First_Rx) = oneshot::channel();

		let (Invalidate_Tx, Invalidate_Rx) = oneshot::channel();

		// Queue both commands before the actor runs. On the current-thread
		// test runtime the actor drains them in one batch, so Invalidate
		// supersedes the admitted operation before its task can settle.
		Handle
			.Inner
			.Actor
			.try_send(Command::Ensure {
				Root: Root.clone(),
				Snapshot: String::from("missing"),
				Policy: Policy::Off,
				Reply: First_Tx,
			})
			.expect("enqueue ensure");

		Handle
			.Inner
			.Actor
			.try_send(Command::Invalidate { Reply: Invalidate_Tx })
			.expect("enqueue invalidate");

		let Refused = First_Rx
			.await
			.expect("ensure reply")
			.expect_err("invalidate must supersede the in-flight request");

		assert!(Refused.contains("superseded"), "{Refused}");

		assert_eq!(Invalidate_Rx.await.expect("invalidate reply"), 1);

		// Let the already-admitted operation settle; its completion must be
		// rejected as stale instead of being applied to the new generation.
		for _ in 0..1000 {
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
				.any(|Each| Each.Kind == Record_Kind::Invalidated)
		);

		assert!(View.Ledger.iter().any(|Each| Each.Kind == Record_Kind::Stale));

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

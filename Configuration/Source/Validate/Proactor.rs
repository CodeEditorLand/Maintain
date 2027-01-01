//! # Validate::Proactor: single-owner completion session over the static validators
//!
//! ## Contract
//!
//! - `Start(Options, Sink)` spawns one `Reactor` session that owns the
//!   in-flight validator jobs, session generation, counters, bounded outcome
//!   ledger and `Latest<Arc<Snapshot>>`. `Start_With(Options, Runner, Sink)` is
//!   the same session over a caller-supplied `Runner` (deterministic tests or
//!   custom job bodies); `Registry_Runner()` is the production runner that
//!   resolves `Validate::Registry::Find(Name)` and calls the existing
//!   `Checker::Run(Options)` - no validator logic is duplicated here.
//! - Typed `Command::Job { Name, Root, Options, Options_Key, Lane, Reply }`
//!   runs one registered validator. The reply is the existing typed
//!   `ValidateModel::Report::Report` (`Name` + ordered `Result` rows with
//!   `Level`), never text or a `bool`. Unknown names, panics, overload,
//!   cancellation and timeouts are typed `Err(String)` refusals; a panic is
//!   caught in the worker and returned as `validator panicked: <message>`.
//! - `Handle::{Validator, Validator_In}` run one validator; `Handle::{Run,
//!   Run_In}` run the selected validators in `Registry::All` order through the
//!   session and assemble the same aggregated `Report::Report` that
//!   `Validate::Run` produces (same `[<validator>]` row prefixing, same
//!   `validate (<names>)` report name, same unknown `--Only` rows, same panic
//!   row). Ordering and aggregation live in the caller's await loop; each job
//!   is owned by the session actor.
//! - Bounded lanes: every job declares a `Lane` (`Interactive`, `Normal`,
//!   `Background`) and admission refuses with a typed `Overloaded` reply when
//!   that lane already holds its configured capacity. On top of the lane bound,
//!   every admitted operation takes one of `Options::Max_In_Flight`
//!   `Operations` permits. Neither check ever waits inside the actor loop.
//! - Single-flight: jobs with the same `(Name, Root, Options_Key)` share one
//!   in-flight operation and one reply. `Options_Key` is the caller-computed
//!   fingerprint of every run-affecting option (`Strict`, `Update_Baseline`,
//!   `Directory`, the bundle budgets, `Require`, `Production`);
//!   `JSON`/`Quiet`/`Only` affect only printing or selection and are not part
//!   of the key. Distinct names, roots, options or session generations never
//!   share work. Only in-flight work is coalesced inside one session; across
//!   runs, `Registry_Runner` reuses the shared `Validate::Incremental`
//!   pass-outcome cache, which replays an exact passing report only when the
//!   validator's input/owner/generator/configuration digests are unchanged.
//! - Every admitted job is a `Reactor::Operation::Operations` entry with a
//!   generational `RequestKey`, a total deadline (`Options::Timeout`) and a
//!   permit. The job body runs on `Hosted::Execution::Spawn::Blocking`
//!   (`Lane::Background`), never on the actor task.
//! - Read-only guarantee: every validator job enters `Facts::Read_Only` on its
//!   blocking worker thread, so any shared Deriver prelude reached by a
//!   validator verifies facts read-only and never runs `Rest Fact`; the only
//!   repository writes a validation run can make remain the documented
//!   `--UpdateBaseline` (ratchet baseline) flag. A passing validator report
//!   also records its pass marker and content object in the shared
//!   `Hosted::Stage::Cache` under `Target/build-reactor`; that is cache state,
//!   not a repository artifact, and a disabled cache writes nothing.
//! - Cancellation/timeout: `Cancel`, `Cancel_All`, `Invalidate` and handle drop
//!   settle live operations as `Cancelled`; `Options::Timeout` settles them
//!   `Timed_Out`. A validator is synchronous CPU/IO, so cancellation stops
//!   waiting and rejects the result; it cannot preempt an in-progress check.
//! - Stale results: `Invalidate` increments the session generation, drains
//!   every in-flight entry, replies to its waiters and cancels the operations.
//!   A completion whose operation key is no longer live, or whose entry
//!   generation differs from the session generation, is recorded as `Stale` and
//!   never applied to the new generation.
//! - Outcomes are a closed vocabulary (`Record_Kind`); every settlement is
//!   appended to a `Ring` bounded by `Options::Ledger` (evictions counted in
//!   `Ledger_Dropped`). Counters cover submitted, coalesced, completed, failed,
//!   cancelled, timed out, rejected, stale and invalidated; completed rows also
//!   carry the typed verdict (`Passed` = `Report::Ok(false)`) and `Counts`.
//! - Observation: `Handle::Snapshot()` returns the newest immutable `Snapshot`
//!   (generation, in-flight count, per-lane counts, deterministic `Progress`
//!   rows for live jobs, counters, ledger, runtime metrics);
//!   `Handle::Subscribe()` returns the `Latest` watch receiver for progress.
//! - Opt-in: the module exists only behind the `Reactor` Cargo feature, and
//!   `Requested()` gates the consumers on `LAND_REACTOR_VALIDATE` (truthy
//!   `1`/`true`/`on`/`yes`/`enabled`). Off by default, so `Validate::Run` stays
//!   the default path unchanged.
//! - Shutdown: the last external `Handle` sends `Shutdown`; the session cancels
//!   in-flight work, replies to waiters, drops its `Operations` handle, aborts
//!   the forwarding proactor and releases its own mailbox clone so the actor
//!   task drains and ends. `Drop` uses `try_current()` and never panics.
//!
//! ## Limits
//!
//! - `Start`/`Start_With` require a Tokio runtime context (they spawn the actor
//!   and forwarding proactor); they panic otherwise, exactly like
//!   `Actor::spawn`. `Snapshot()`, `Subscribe()` and `is_closed()` need no
//!   runtime.
//! - `Run(Options)` (the synchronous convenience used by the CLI and gate
//!   consumers) builds a current-thread runtime per call and falls back to
//!   `Validate::Run` when already inside a Tokio runtime or when the runtime
//!   cannot be built; it is a single-flight owner only for the callers that
//!   share one `Handle`.
//! - A cancelled blocking validator may finish its current check after the
//!   caller has already received the cancellation; the result is discarded and
//!   the session never applies it.
//! - The bounded ledger keeps outcome summaries (`Passed` + `Counts`), not the
//!   report rows; callers that need the full report await the reply.
//! - Dropping the last `Handle` outside a Tokio runtime sends `Shutdown` with
//!   `try_send` (best effort); if the mailbox is full the actor drains the
//!   queued commands and ends when the runtime is torn down.

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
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
use ::ValidateModel::Report as Report_Model;

/// The typed validator result returned by one job (the existing report model).
pub type Report = Report_Model::Report;

/// The concurrency class of one validation job.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lane {
	/// A single validator requested directly by a caller (for example
	/// `--Only <name>`), kept responsive ahead of bulk suites.
	Interactive,

	/// The default lane for `Handle::Validator` and `Handle::Run`.
	Normal,

	/// Advisory or low-priority validation jobs that should never crowd out
	/// interactive or normal work.
	Background,
}

impl Lane {
	/// The spelling used in capacity messages and ledger rows.
	pub fn As_Str(self) -> &'static str {
		match self {
			Lane::Interactive => "Interactive",

			Lane::Normal => "Normal",

			Lane::Background => "Background",
		}
	}
}

/// A validation job body: run one named validator with the given options.
pub type Runner = Arc<
	dyn Fn(
			&str,

			&::ValidateModel::Options::ValidateModelOptionsRow,
		) -> Result<Report, String>
		+ Send
		+ Sync
		+ 'static,
>;

/// The production runner: resolve one registry row and run it, converting a
/// panic into a typed error instead of unwinding the worker thread.
pub fn Registry_Runner() -> Runner { Arc::new(Run_Registry) }

/// Run one registered validator and return its typed report.
///
/// Unknown names and panics are typed `Err(String)` refusals. The read-only
/// facts guard is entered by the session worker around every job body.
pub fn Run_Registry(
	Name: &str,

	Options: &::ValidateModel::Options::ValidateModelOptionsRow,
) -> Result<Report, String> {
	let Checker = crate::Validate::Registry::Find(Name)
		.ok_or_else(|| format!("unknown validator `{Name}`"))?;

	match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
		let Session =
			crate::Validate::Incremental::Session::New(&Options.Root_Path());

		crate::Validate::Incremental::Run_Validator(&Session, &Checker, Options)
	})) {
		Ok(Report) => Ok(Report),

		Err(Cause) => {
			Err(format!("validator panicked: {}", Panic_Text(&*Cause)))
		},
	}
}

/// Extract the message from a caught panic payload.
fn Panic_Text(Cause: &(dyn std::any::Any + Send)) -> String {
	match Cause.downcast_ref::<&str>() {
		Some(Message) => (*Message).to_string(),

		None => {
			match Cause.downcast_ref::<String>() {
				Some(Message) => Message.clone(),

				None => String::from("validator panicked"),
			}
		},
	}
}

/// Bounds, lanes and deadline of one validation session.
#[derive(Clone, Debug)]
pub struct Options {
	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum admitted operations holding an `Operations` permit (clamped
	/// `1..=64`). The global backstop above the per-lane caps.
	pub Max_In_Flight: usize,

	/// Maximum in-flight jobs in `Lane::Interactive` (clamped `1..=64`).
	pub Interactive_Capacity: usize,

	/// Maximum in-flight jobs in `Lane::Normal` (clamped `1..=64`).
	pub Normal_Capacity: usize,

	/// Maximum in-flight jobs in `Lane::Background` (clamped `1..=64`).
	pub Background_Capacity: usize,

	/// Total deadline of one validation job.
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

			Interactive_Capacity: 2,

			Normal_Capacity: 2,

			Background_Capacity: 1,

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

		self.Interactive_Capacity = self.Interactive_Capacity.clamp(1, 64);

		self.Normal_Capacity = self.Normal_Capacity.clamp(1, 64);

		self.Background_Capacity = self.Background_Capacity.clamp(1, 64);

		self.Ledger = self.Ledger.min(1024);

		self
	}

	/// The configured capacity of one lane.
	fn Lane_Capacity(&self, Lane: Lane) -> usize {
		match Lane {
			Lane::Interactive => self.Interactive_Capacity,

			Lane::Normal => self.Normal_Capacity,

			Lane::Background => self.Background_Capacity,
		}
	}
}

/// Lifecycle counters of one session, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	/// Operations admitted to `Operations` (one per distinct flight key).
	pub Submitted: u64,

	/// Duplicate requests that joined an existing in-flight operation.
	pub Coalesced: u64,

	/// Operations settled `Completed(Ok(_))` with a typed report.
	pub Completed: u64,

	/// Operations settled with a refusal (unknown validator, panic, worker
	/// failure).
	pub Failed: u64,

	/// Operations settled `Cancelled`.
	pub Cancelled: u64,

	/// Operations settled `TimedOut`.
	pub Timed_Out: u64,

	/// Admissions refused because a lane cap or the in-flight permit bound was
	/// reached, or the runtime was closed.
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
	/// The operation returned `Ok(Report)`.
	Completed,

	/// The operation returned a typed error (unknown validator, panic, worker
	/// failure).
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

	pub Name: String,

	pub Root: PathBuf,

	pub Options_Key: String,

	pub Lane: Lane,

	/// Session generation the operation was admitted under.
	pub Generation: u64,

	pub Outcome: Record_Kind,

	/// Typed verdict of a `Completed` row: `Report::Ok(false)` (no error
	/// rows); `None` for every non-completed outcome.
	pub Passed: Option<bool>,

	/// Severity counts of a `Completed` row; `None` otherwise.
	pub Counts: Option<Report_Model::Counts>,

	/// The refusal/cancellation message, when the row is not a success.
	pub Message: Option<String>,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
	Started {
		Op: RequestKey,

		Name: String,

		Root: PathBuf,

		Lane: Lane,
	},

	Coalesced {
		Name: String,

		Root: PathBuf,

		Lane: Lane,
	},

	Settled {
		Op: RequestKey,

		Name: String,

		Lane: Lane,

		Outcome: Record_Kind,

		Passed: Option<bool>,

		Message: Option<String>,
	},

	Stale {
		Op: RequestKey,
	},

	Rejected {
		Name: String,

		Root: PathBuf,

		Lane: Lane,
	},

	Invalidated {
		Generation: u64,

		Superseded: usize,
	},

	Shutdown {
		Cancelled: usize,
	},
}

/// Per-lane in-flight counts published in a snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lane_Counts {
	pub Interactive: usize,

	pub Normal: usize,

	pub Background: usize,
}

/// One live job as seen through `Handle::Snapshot()` / `Handle::Subscribe()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct In_Flight_View {
	pub Op: RequestKey,

	pub Name: String,

	pub Root: PathBuf,

	pub Options_Key: String,

	pub Lane: Lane,

	pub Generation: u64,

	/// Number of callers coalesced onto this operation, including the first.
	pub Waiters: usize,
}

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	pub Generation: u64,

	pub In_Flight: usize,

	pub Closed: bool,

	pub Max_In_Flight: usize,

	pub In_Flight_By_Lane: Lane_Counts,

	/// Live jobs in deterministic `(Name, Root, Options_Key)` order.
	pub Progress: Vec<In_Flight_View>,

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
	Job {
		Name: String,

		Root: PathBuf,

		Options: ::ValidateModel::Options::ValidateModelOptionsRow,

		Options_Key: String,

		Lane: Lane,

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

	Lane: Lane,

	Name: String,

	Root: PathBuf,

	Options_Key: String,

	Waiters: Vec<oneshot::Sender<Result<Report, String>>>,
}

type Flight_Key = (String, PathBuf, String);

type Actor_Slot = Arc<Mutex<Option<ReactorHandle<Command>>>>;

fn Slot_Lock(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

/// The caller-computed fingerprint of every run-affecting validator option.
///
/// `JSON`, `Quiet` and `Only` change only printing or selection, not what a
/// validator computes; `Root` is a separate part of the flight key.
pub fn Fingerprint(
	Options: &::ValidateModel::Options::ValidateModelOptionsRow,
) -> String {
	format!(
		"strict={};update-baseline={};dir={:?};max-total={:?};max-file={:?};require={};production={}",
		Options.Strict,
		Options.Update_Baseline,
		Options.Directory,
		Options.Max_Total_Bytes,
		Options.Max_File_Bytes,
		Options.Require,
		Options.Production,
	)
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

/// The single owner of validation session state.
struct Owner {
	Options: Options,

	Runner: Runner,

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

impl Owner {
	/// Publish a fresh immutable view after every state transition.
	fn Publish(&self) {
		let mut Progress: Vec<In_Flight_View> = self
			.In_Flight
			.values()
			.map(|Flight| {
				In_Flight_View {
					Op: Flight.Op,
					Name: Flight.Name.clone(),
					Root: Flight.Root.clone(),
					Options_Key: Flight.Options_Key.clone(),
					Lane: Flight.Lane,
					Generation: Flight.Generation,
					Waiters: Flight.Waiters.len(),
				}
			})
			.collect();

		Progress.sort_by(|Left, Right| {
			(Left.Name.as_str(), Left.Root.as_path(), Left.Options_Key.as_str())
				.cmp(&(
					Right.Name.as_str(),
					Right.Root.as_path(),
					Right.Options_Key.as_str(),
				))
		});

		let mut Lanes = Lane_Counts::default();

		for Flight in self.In_Flight.values() {
			match Flight.Lane {
				Lane::Interactive => Lanes.Interactive += 1,

				Lane::Normal => Lanes.Normal += 1,

				Lane::Background => Lanes.Background += 1,
			}
		}

		let Snapshot = Snapshot {
			Generation: self.Generation,

			In_Flight: self.In_Flight.len(),

			Closed: self.Closed,

			Max_In_Flight: self.Options.Max_In_Flight,

			In_Flight_By_Lane: Lanes,

			Progress,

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
	fn Take_Flight(&mut self, Op: RequestKey) -> Option<Flight> {
		let Key = self
			.In_Flight
			.iter()
			.find_map(|(Key, Flight)| (Flight.Op == Op).then(|| Key.clone()))?;

		self.In_Flight.remove(&Key)
	}

	/// Record a completion that no live flight (or no live generation) owns.
	fn Stale_Completion(&mut self, Op: RequestKey, out: &mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record(Record {
			Op,
			Name: String::new(),
			Root: PathBuf::new(),
			Options_Key: String::new(),
			Lane: Lane::Normal,
			Generation: self.Generation,
			Outcome: Record_Kind::Stale,
			Passed: None,
			Counts: None,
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
		let (Kind, Reply): (Record_Kind, Result<Report, String>) = match Outcome
		{
			Operation_Outcome::Completed(Value) => {
				(Record_Kind::Completed, Ok(Value))
			},

			Operation_Outcome::Failed(Why)
			| Operation_Outcome::Degraded(Why) => (Record_Kind::Failed, Err(Why)),

			Operation_Outcome::Cancelled => {
				(
					Record_Kind::Cancelled,
					Err(String::from("validation request was cancelled")),
				)
			},

			Operation_Outcome::TimedOut => {
				(
					Record_Kind::Timed_Out,
					Err(format!(
						"validation request exceeded the {:?} deadline",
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

		let (Passed, Counts) = match &Reply {
			Ok(Value) => (Some(Value.Ok(false)), Some(Value.Counts())),

			Err(_) => (None, None),
		};

		let Message = Reply.as_ref().err().cloned();

		self.Record(Record {
			Op,
			Name: Flight.Name.clone(),
			Root: Flight.Root,
			Options_Key: Flight.Options_Key,
			Lane: Flight.Lane,
			Generation: Flight.Generation,
			Outcome: Kind,
			Passed,
			Counts,
			Message: Message.clone(),
		});

		out.push(Event::Settled {
			Op,
			Name: Flight.Name,
			Lane: Flight.Lane,
			Outcome: Kind,
			Passed,
			Message,
		});

		for Waiter in Flight.Waiters {
			let _ = Waiter.send(Reply.clone());
		}

		self.Publish();
	}

	/// Admit one validation job, coalesce it onto the live flight for its key,
	/// or refuse it explicitly when its lane or the permit pool is full.
	fn Run(
		&mut self,

		Name: String,

		Root: PathBuf,

		Options: ::ValidateModel::Options::ValidateModelOptionsRow,

		Options_Key: String,

		Lane: Lane,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply
				.send(Err(String::from("validation proactor is shut down")));

			return;
		}

		let Key = (Name.clone(), Root.clone(), Options_Key.clone());

		if let Some(Flight) = self.In_Flight.get_mut(&Key) {
			Flight.Waiters.push(Reply);

			self.Counters.Coalesced += 1;

			out.push(Event::Coalesced { Name, Root, Lane });

			self.Publish();

			return;
		}

		let Lane_Capacity = self.Options.Lane_Capacity(Lane);

		let Lane_In_Flight =
			self.In_Flight.values().filter(|Each| Each.Lane == Lane).count();

		if Lane_In_Flight >= Lane_Capacity {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected {
				Name: Name.clone(),
				Root: Root.clone(),
				Lane,
			});

			self.Publish();

			let _ = Reply.send(Err(format!(
				"validation proactor lane {} is at capacity ({Lane_Capacity} in \
				 flight); retry later",
				Lane.As_Str()
			)));

			return;
		}

		let Some(Operations) = self.Operations.as_ref() else {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected { Name, Root, Lane });

			self.Publish();

			let _ = Reply
				.send(Err(String::from("validation proactor is shut down")));

			return;
		};

		let Task_Runner = Arc::clone(&self.Runner);

		let Task_Name = Name.clone();

		let Handle = match Operations.try_submit_timeout(
			async move {
				let Task = Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,
					move || {
						// Every validation job runs read-only: enter the
						// thread-local facts guard on the blocking worker
						// thread so any shared Deriver prelude reached by a
						// validator verifies facts read-only and never runs
						// `Rest Fact`.
						let _Read_Only = ::Facts::Read_Only::Enter();

						Task_Runner(&Task_Name, &Options)
					},
				)
				.await;

				Task.await
					.map_err(|Why| format!("validator worker failed: {Why}"))?
			},
			self.Options.Timeout,
		) {
			Ok(Handle) => Handle,

			Err(SubmitError::Overloaded(_)) => {
				self.Counters.Rejected += 1;

				out.push(Event::Rejected {
					Name: Name.clone(),
					Root: Root.clone(),
					Lane,
				});

				self.Publish();

				let _ = Reply.send(Err(format!(
					"validation proactor is at capacity ({} in flight); \
						 retry later",
					self.Options.Max_In_Flight
				)));

				return;
			},

			Err(SubmitError::Closed(_)) => {
				self.Counters.Rejected += 1;

				out.push(Event::Rejected { Name, Root, Lane });

				self.Publish();

				let _ = Reply.send(Err(String::from(
					"validation proactor is shut down",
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
				Generation: self.Generation,
				Lane,
				Name: Name.clone(),
				Root: Root.clone(),
				Options_Key,
				Waiters: vec![Reply],
			},
		);

		self.Counters.Submitted += 1;

		out.push(Event::Started { Op, Name, Root, Lane });

		self.Publish();
	}

	/// Cancel every live flight in the runtime and reply to its waiters.
	fn Supersede(
		&mut self,

		Reason: &str,

		Outcome: Record_Kind,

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
				Name: Flight.Name.clone(),
				Root: Flight.Root,
				Options_Key: Flight.Options_Key,
				Lane: Flight.Lane,
				Generation: Flight.Generation,
				Outcome,
				Passed: None,
				Counts: None,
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

impl ReactorTrait for Owner {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Job { Name, Root, Options, Options_Key, Lane, Reply } => {
				self.Run(Name, Root, Options, Options_Key, Lane, Reply, out);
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

				let Superseded = self.Supersede(
					"validation request superseded by invalidation",
					Record_Kind::Invalidated,
					out,
				);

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
					"validation proactor is shutting down",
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

/// Cheap cloneable handle to one running validation session.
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

	/// Observe every newly published snapshot (progress, counters, ledger).
	pub fn Subscribe(&self) -> tokio::sync::watch::Receiver<Arc<Snapshot>> {
		self.Inner.View.subscribe()
	}

	/// Whether the session command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }

	/// Run one registered validator in the `Normal` lane.
	///
	/// # Errors
	///
	/// Returns the validator's typed refusal (unknown name, panic, worker
	/// failure), the cancellation/timeout message, or a shutdown/capacity
	/// refusal.
	pub async fn Validator(
		&self,

		Name: impl Into<String>,

		Options: &::ValidateModel::Options::ValidateModelOptionsRow,
	) -> Result<Report, String> {
		self.Validator_In(Lane::Normal, Name, Options).await
	}

	/// Run one registered validator in an explicit lane.
	///
	/// # Errors
	///
	/// Returns the validator's typed refusal (unknown name, panic, worker
	/// failure), the cancellation/timeout message, or a shutdown/lane/global
	/// capacity refusal.
	pub async fn Validator_In(
		&self,

		Lane: Lane,

		Name: impl Into<String>,

		Options: &::ValidateModel::Options::ValidateModelOptionsRow,
	) -> Result<Report, String> {
		let Name = Name.into();

		// Root resolution and option fingerprinting happen in the caller's
		// task, never in the actor loop.
		let Root = Options.Root_Path();

		let Options_Key = Fingerprint(Options);

		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Job {
				Name,
				Root,
				Options: Options.clone(),
				Options_Key,
				Lane,
				Reply,
			})
			.await
			.map_err(|_| String::from("validation proactor is closed"))?;

		Response.await.map_err(|_| {
			String::from("validation proactor dropped the request")
		})?
	}

	/// Run every selected validator in `Registry::All` order and return the
	/// aggregated report `Validate::Run` produces.
	pub async fn Run(
		&self,

		Options: &::ValidateModel::Options::ValidateModelOptionsRow,
	) -> Report {
		self.Run_In(Lane::Normal, Options).await
	}

	/// Run every selected validator in `Registry::All` order on one lane.
	pub async fn Run_In(
		&self,

		Lane: Lane,

		Options: &::ValidateModel::Options::ValidateModelOptionsRow,
	) -> Report {
		let Only = Options.Only_Names();

		let Checkers = crate::Validate::Registry::All();

		let Known: Vec<String> =
			Checkers.iter().map(|Each| Each.Name.to_string()).collect();

		let mut Results: Vec<Report_Model::Result> = Vec::new();

		let mut Ran: Vec<String> = Vec::new();

		if let Some(Only) = &Only {
			for Name in Only {
				if !Known.iter().any(|Each| Each == Name) {
					Results.push(Report_Model::Result {
						Check: format!("[validate] unknown validator '{Name}'"),
						Detail: format!("known: {}", Known.join(", ")),
						Level: Report_Model::Level::Error,
					});
				}
			}
		}

		for Checker in &Checkers {
			if let Some(Only) = &Only {
				if !Only.iter().any(|Each| Each == Checker.Name) {
					continue;
				}
			}

			match self.Validator_In(Lane, Checker.Name, Options).await {
				Ok(Validator_Report) => {
					Ran.push(Checker.Name.to_string());

					for Each in Validator_Report.Results {
						Results.push(Report_Model::Result {
							Check: format!("[{}] {}", Checker.Name, Each.Check),
							Detail: Each.Detail,
							Level: Each.Level,
						});
					}
				},

				Err(Why) => {
					let (Check, Detail) = match Why
						.strip_prefix("validator panicked: ")
					{
						Some(Detail) => {
							(
								format!("[{}] validator crashed", Checker.Name),
								Detail.to_string(),
							)
						},

						None => {
							(
								format!("[{}] validator failed", Checker.Name),
								Why,
							)
						},
					};

					Results.push(Report_Model::Result {
						Check,
						Detail,
						Level: Report_Model::Level::Error,
					});
				},
			}
		}

		Report_Model::Report {
			Name: format!("validate ({})", Ran.join(", ")),

			Results,
		}
	}

	/// Supersede every in-flight job and return the new session generation.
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
			.map_err(|_| String::from("validation proactor is closed"))?;

		Response.await.map_err(|_| {
			String::from("validation proactor dropped the request")
		})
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
			.map_err(|_| String::from("validation proactor is closed"))?;

		Response.await.map_err(|_| {
			String::from("validation proactor dropped the request")
		})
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
			.map_err(|_| String::from("validation proactor is closed"))?;

		Response.await.map_err(|_| {
			String::from("validation proactor dropped the request")
		})
	}
}

/// Environment switch for the opt-in validation proactor.
pub const Gate_Env: &str = "LAND_REACTOR_VALIDATE";

/// Whether the opt-in validation proactor is requested (`LAND_REACTOR_VALIDATE`
/// truthy: `1`, `true`, `on`, `yes` or `enabled`). Off by default, so the
/// synchronous `Validate::Run` stays the default path.
pub fn Requested() -> bool {
	Hosted::Environment::Read::String(Gate_Env)
		.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}

/// Run the selected validators through a fresh session on a current-thread
/// runtime, returning the same aggregated report `Validate::Run` produces.
///
/// Falls back to `Validate::Run` when already inside a Tokio runtime (a
/// blocking runtime cannot be started from inside one) or when the runtime
/// cannot be built.
pub fn Run(Bag: &::ValidateModel::Options::ValidateModelOptionsRow) -> Report {
	if Hosted::Execution::Runtime::Available() {
		return crate::Validate::Run(Bag);
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return crate::Validate::Run(Bag),
	};

	let Report = Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
		let Handle = Start(Options::default(), |_| {});

		Handle.Run(Bag).await
	});

	if !Report
		.Results
		.iter()
		.any(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
	{
		crate::Validate::Prune_Ledger(Bag);
	}

	Report
}

/// Spawn one validation session over the production registry runner.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start(
	Options: Options,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Launch(Options, Registry_Runner(), Sink)
}

/// Spawn one validation session over a caller-supplied runner.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start_With(
	Options: Options,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Launch(Options, Runner, Sink)
}

fn Launch(
	Options: Options,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,
		In_Flight: 0,
		Closed: false,
		Max_In_Flight: Options.Max_In_Flight,
		In_Flight_By_Lane: Lane_Counts::default(),
		Progress: Vec::new(),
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
		Owner {
			Options: Options.clone(),
			Runner,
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

#[cfg(test)]
mod Tests {
	use std::sync::{Condvar, Mutex as Std_Mutex};

	use ::ValidateModel::Options as Validator_Options;

	use super::*;

	fn Bag() -> Validator_Options::ValidateModelOptionsRow {
		Validator_Options::ValidateModelOptionsRow {
			Root: Some(
				std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
			),
			..Validator_Options::ValidateModelOptionsRow::default()
		}
	}

	fn Pass_Report(Name: &str) -> Report {
		let mut Report = Report_Model::Report::New(Name);

		Report.Pass("ok", "");

		Report
	}

	fn Pass_Runner() -> Runner {
		Arc::new(
			|Name: &str,

			 _Options: &Validator_Options::ValidateModelOptionsRow|
			 -> Result<Report, String> { Ok(Pass_Report(Name)) },
		)
	}

	/// Deterministic release gate for a blocking fake validator; no sleeps.
	struct Gate {
		Open: Std_Mutex<bool>,

		Signal: Condvar,
	}

	impl Gate {
		fn New() -> Arc<Self> {
			Arc::new(Gate {
				Open: Std_Mutex::new(false),
				Signal: Condvar::new(),
			})
		}

		fn Wait(&self) {
			let mut Open =
				self.Open.lock().unwrap_or_else(|Each| Each.into_inner());

			while !*Open {
				Open = self
					.Signal
					.wait(Open)
					.unwrap_or_else(|Each| Each.into_inner());
			}
		}

		fn Release(&self) {
			let mut Open =
				self.Open.lock().unwrap_or_else(|Each| Each.into_inner());

			*Open = true;

			self.Signal.notify_all();
		}
	}

	#[tokio::test]
	async fn Coalesces_Two_Queued_Jobs_For_The_Same_Key() {
		let Handle = Start_With(Options::default(), Pass_Runner(), |_| {});

		let Bag = Bag();

		let Root = Bag.Root_Path();

		let Key = Fingerprint(&Bag);

		let (First_Tx, First_Rx) = oneshot::channel();

		let (Second_Tx, Second_Rx) = oneshot::channel();

		// Both commands are queued before the actor runs, so the actor drains
		// them in one batch: the first admits the operation and the second
		// joins it before the blocking task can settle.
		Handle
			.Inner
			.Actor
			.try_send(Command::Job {
				Name: String::from("profiles"),
				Root: Root.clone(),
				Options: Bag.clone(),
				Options_Key: Key.clone(),
				Lane: Lane::Normal,
				Reply: First_Tx,
			})
			.expect("enqueue first");

		Handle
			.Inner
			.Actor
			.try_send(Command::Job {
				Name: String::from("profiles"),
				Root,
				Options: Bag.clone(),
				Options_Key: Key,
				Lane: Lane::Normal,
				Reply: Second_Tx,
			})
			.expect("enqueue second");

		let First = First_Rx.await.expect("first reply").expect("first report");

		let Second =
			Second_Rx.await.expect("second reply").expect("second report");

		assert_eq!(First, Second, "both callers share one outcome");

		assert_eq!(First.Name, "profiles");

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		assert_eq!(View.Counters.Completed, 1);

		assert_eq!(View.In_Flight, 0);

		assert_eq!(View.In_Flight_By_Lane.Normal, 0);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Outcome, Record_Kind::Completed);

		assert_eq!(View.Ledger[0].Name, "profiles");

		assert_eq!(View.Ledger[0].Lane, Lane::Normal);

		assert_eq!(View.Ledger[0].Passed, Some(true));

		assert_eq!(View.Ledger[0].Counts.map(|Each| Each.Pass), Some(1));
	}

	#[tokio::test]
	async fn Invalidate_Supersedes_Queued_Job_And_Late_Result_Is_Stale() {
		let Handle = Start_With(Options::default(), Pass_Runner(), |_| {});

		let Bag = Bag();

		let Root = Bag.Root_Path();

		let Key = Fingerprint(&Bag);

		let (Run_Tx, Run_Rx) = oneshot::channel();

		let (Invalidate_Tx, Invalidate_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::Job {
				Name: String::from("profiles"),
				Root,
				Options: Bag.clone(),
				Options_Key: Key,
				Lane: Lane::Normal,
				Reply: Run_Tx,
			})
			.expect("enqueue run");

		Handle
			.Inner
			.Actor
			.try_send(Command::Invalidate { Reply: Invalidate_Tx })
			.expect("enqueue invalidate");

		let Refused = Run_Rx
			.await
			.expect("run reply")
			.expect_err("invalidate must supersede the in-flight request");

		assert!(Refused.contains("superseded"), "{Refused}");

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

	#[tokio::test]
	async fn Lane_Capacity_Refuses_Overload_And_Recovers() {
		let Gate = Gate::New();

		let Held = Arc::clone(&Gate);

		let Runner: Runner = Arc::new(
			move |Name: &str,

			      _Options: &Validator_Options::ValidateModelOptionsRow|
			      -> Result<Report, String> {
				if Name == "slow" {
					Held.Wait();
				}

				Ok(Pass_Report(Name))
			},
		);

		let Handle = Start_With(
			Options {
				Normal_Capacity: 1,
				Max_In_Flight: 4,
				..Options::default()
			},
			Runner,
			|_| {},
		);

		let Bag = Bag();

		let First_Handle = Handle.clone();

		let First_Bag = Bag.clone();

		let First = tokio::spawn(async move {
			First_Handle.Validator_In(Lane::Normal, "slow", &First_Bag).await
		});

		for _ in 0..2000 {
			if Handle.Snapshot().In_Flight == 1 {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		assert_eq!(View.In_Flight, 1);

		assert_eq!(View.In_Flight_By_Lane.Normal, 1);

		assert_eq!(View.Progress.len(), 1);

		assert_eq!(View.Progress[0].Name, "slow");

		assert_eq!(View.Progress[0].Lane, Lane::Normal);

		assert_eq!(View.Progress[0].Waiters, 1);

		let Refused = Handle
			.Validator_In(Lane::Normal, "other", &Bag)
			.await
			.expect_err("a full lane must refuse explicitly");

		assert!(Refused.contains("lane Normal is at capacity"), "{Refused}");

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Rejected, 1);

		assert_eq!(View.Counters.Submitted, 1);

		Gate.Release();

		assert_eq!(
			First.await.expect("join").expect("first validator").Name,
			"slow"
		);

		for _ in 0..2000 {
			if Handle.Snapshot().In_Flight == 0 {
				break;
			}

			tokio::task::yield_now().await;
		}

		assert_eq!(
			Handle
				.Validator_In(Lane::Normal, "other", &Bag)
				.await
				.expect("the lane slot must be released after settlement")
				.Name,
			"other"
		);
	}

	#[tokio::test]
	async fn Global_Permit_Refuses_Overload_And_Recovers() {
		let Gate = Gate::New();

		let Held = Arc::clone(&Gate);

		let Runner: Runner = Arc::new(
			move |Name: &str,

			      _Options: &Validator_Options::ValidateModelOptionsRow|
			      -> Result<Report, String> {
				if Name == "slow" {
					Held.Wait();
				}

				Ok(Pass_Report(Name))
			},
		);

		let Handle = Start_With(
			Options {
				Max_In_Flight: 1,
				Interactive_Capacity: 4,
				Normal_Capacity: 4,
				Background_Capacity: 4,
				..Options::default()
			},
			Runner,
			|_| {},
		);

		let Bag = Bag();

		let First_Handle = Handle.clone();

		let First_Bag = Bag.clone();

		let First = tokio::spawn(async move {
			First_Handle.Validator_In(Lane::Normal, "slow", &First_Bag).await
		});

		for _ in 0..2000 {
			if Handle.Snapshot().In_Flight == 1 {
				break;
			}

			tokio::task::yield_now().await;
		}

		// A different lane has spare lane capacity, so only the global permit
		// pool can refuse this job.
		let Refused = Handle
			.Validator_In(Lane::Background, "other", &Bag)
			.await
			.expect_err("the global permit bound must refuse explicitly");

		assert!(Refused.contains("is at capacity (1 in flight)"), "{Refused}");

		assert_eq!(Handle.Snapshot().Counters.Rejected, 1);

		Gate.Release();

		assert_eq!(
			First.await.expect("join").expect("first validator").Name,
			"slow"
		);

		for _ in 0..2000 {
			if Handle.Snapshot().In_Flight == 0 {
				break;
			}

			tokio::task::yield_now().await;
		}

		assert_eq!(
			Handle
				.Validator_In(Lane::Background, "other", &Bag)
				.await
				.expect("the permit must be released after settlement")
				.Name,
			"other"
		);
	}

	#[tokio::test]
	async fn Zero_Timeout_Settles_TimedOut() {
		let Handle = Start_With(
			Options { Timeout: Duration::ZERO, ..Options::default() },
			Pass_Runner(),
			|_| {},
		);

		let Error = Handle
			.Validator("profiles", &Bag())
			.await
			.expect_err("zero timeout must settle TimedOut");

		assert!(Error.contains("deadline"), "unexpected message: {Error}");

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Timed_Out, 1);

		assert_eq!(View.Counters.Completed, 0);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Outcome, Record_Kind::Timed_Out);

		assert_eq!(View.Ledger[0].Passed, None);

		assert_eq!(
			View.Counters,
			Counters { Timed_Out: 1, ..Counters::default() }
		);
	}

	#[tokio::test]
	async fn Cancel_All_Settles_Live_Job_As_Cancelled() {
		let Gate = Gate::New();

		let Held = Arc::clone(&Gate);

		let Runner: Runner = Arc::new(
			move |Name: &str,

			      _Options: &Validator_Options::ValidateModelOptionsRow|
			      -> Result<Report, String> {
				Held.Wait();

				Ok(Pass_Report(Name))
			},
		);

		let Handle = Start_With(Options::default(), Runner, |_| {});

		let Bag = Bag();

		let Waiter_Handle = Handle.clone();

		let Waiter_Bag = Bag.clone();

		let Waiter = tokio::spawn(async move {
			Waiter_Handle.Validator("slow", &Waiter_Bag).await
		});

		for _ in 0..2000 {
			if Handle.Snapshot().In_Flight == 1 {
				break;
			}

			tokio::task::yield_now().await;
		}

		assert_eq!(Handle.Snapshot().In_Flight, 1);

		assert_eq!(Handle.Cancel_All().await.expect("cancel all"), 1);

		Gate.Release();

		let Refused = Waiter
			.await
			.expect("join")
			.expect_err("a cancelled job must refuse");

		assert!(Refused.contains("cancelled"), "{Refused}");

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Cancelled, 1);

		assert_eq!(View.Counters.Completed, 0);

		assert_eq!(View.In_Flight, 0);

		assert!(
			View.Ledger
				.iter()
				.any(|Each| Each.Outcome == Record_Kind::Cancelled)
		);
	}

	#[tokio::test]
	async fn Unknown_Validator_Is_A_Typed_Failure() {
		let Handle = Start(Options::default(), |_| {});

		let Error = Handle
			.Validator("no-such-validator", &Bag())
			.await
			.expect_err("an unknown validator must refuse");

		assert!(
			Error.contains("unknown validator `no-such-validator`"),
			"{Error}"
		);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Failed, 1);

		assert_eq!(View.Counters.Completed, 0);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Outcome, Record_Kind::Failed);

		assert_eq!(View.Ledger[0].Passed, None);

		assert!(
			View.Ledger[0]
				.Message
				.as_deref()
				.is_some_and(|Each| Each.contains("unknown validator"))
		);
	}

	#[tokio::test]
	async fn Read_Only_Facts_Guard_Is_Entered_On_The_Worker_Thread() {
		let Runner: Runner = Arc::new(
			|Name: &str,

			 _Options: &Validator_Options::ValidateModelOptionsRow|
			 -> Result<Report, String> {
				if !::Facts::Read_Only::Active() {
					return Err(String::from(
						"validator worker ran without the read-only facts guard",
					));
				}

				Ok(Pass_Report(Name))
			},
		);

		assert_eq!(
			Start_With(Options::default(), Runner, |_| {})
				.Validator("guarded", &Bag())
				.await
				.expect("guarded validator")
				.Name,
			"guarded"
		);

		// The guard is thread-local to the worker; the caller's thread is not
		// left read-only.
		assert!(!::Facts::Read_Only::Active());
	}

	#[tokio::test]
	async fn Suite_Preserves_Registry_Order_And_Prefixes_Rows() {
		let Runner: Runner = Arc::new(
			|Name: &str,

			 _Options: &Validator_Options::ValidateModelOptionsRow|
			 -> Result<Report, String> {
				let mut Report = Report_Model::Report::New(Name);

				Report.Pass("ok", Name);

				Ok(Report)
			},
		);

		let Handle = Start_With(Options::default(), Runner, |_| {});

		let Report = Handle.Run(&Bag()).await;

		let Expected: Vec<&'static str> = crate::Validate::Registry::All()
			.into_iter()
			.map(|Each| Each.Name)
			.collect();

		assert_eq!(Report.Name, format!("validate ({})", Expected.join(", ")));

		let Observed: Vec<String> =
			Report.Results.iter().map(|Each| Each.Check.clone()).collect();

		let Wanted: Vec<String> =
			Expected.iter().map(|Name| format!("[{Name}] ok")).collect();

		assert_eq!(Observed, Wanted);

		assert!(
			Report
				.Results
				.iter()
				.all(|Each| Each.Level == Report_Model::Level::Pass)
		);

		assert!(Report.Ok(false));

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Completed as usize, Expected.len());

		assert_eq!(View.Counters.Submitted as usize, Expected.len());

		assert_eq!(View.In_Flight, 0);
	}

	#[tokio::test]
	async fn Suite_Reports_Unknown_Only_Names_Like_Sync_Run() {
		let Handle = Start_With(Options::default(), Pass_Runner(), |_| {});

		let Bag = Validator_Options::ValidateModelOptionsRow {
			Root: Some(
				std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
			),

			Only: Some(vec![
				String::from("profiles"),
				String::from("does-not-exist"),
			]),
			..Validator_Options::ValidateModelOptionsRow::default()
		};

		let Report = Handle.Run(&Bag).await;

		assert_eq!(Report.Results.len(), 2);

		assert_eq!(
			Report.Results[0].Check,
			"[validate] unknown validator 'does-not-exist'"
		);

		assert_eq!(Report.Results[0].Level, Report_Model::Level::Error);

		assert_eq!(Report.Results[1].Check, "[profiles] ok");

		assert_eq!(Report.Name, "validate (profiles)");
	}
}

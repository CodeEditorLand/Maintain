//! # Build::Coordinator: opt-in single-owner build-stage coordinator
//!
//! ## Contract
//!
//! - `Start(Options, Runner, Sink)` spawns one `Reactor` session that owns the
//!   active build run: its ordered stage plan, per-stage states, session
//!   generation, cancellation token, counters, bounded outcome ledger and
//!   `Latest<Arc<Snapshot>>`. `Runner` is the caller-supplied stage body
//!   `Fn(&Invocation) -> Result<String, String>`; the coordinator never
//!   implements a build step itself.
//! - `Start_With_Clock(Options, Clock, Runner, Sink)` is the same session over
//!   an injected `Hosted::Time::Clock`; every run and stage duration is a
//!   monotonic uptime delta on that clock (tests pass a `Manual_Clock`).
//! - Typed commands (`Command`): `Run { Plan, Key, Mode, Reply }` admits one
//!   ordered plan, `Cancel { Op, Reply }` cancels the live stage operation,
//!   `Cancel_All`, `Invalidate` supersedes the live run under a new generation,
//!   `Completed(Completion<String, String>)` routes an `Operations` settlement
//!   back to the owner, and `Shutdown` is the graceful stop sent by the last
//!   external `Handle`.
//! - Typed events (`Event`): `Run_Started`, `Stage_Started`, `Stage_Settled`,
//!   `Run_Settled`, `Coalesced`, `Rejected`, `Stale`, `Invalidated` and
//!   `Shutdown` are emitted through the actor outbox in transition order.
//! - Ordered, completion-driven execution: a run starts its first stage only;
//!   when `Operations` settles that stage (`Command::Completed`), the owner
//!   records the settlement and starts the next stage. Stage bodies run on
//!   `Hosted::Execution::Spawn::Blocking` (`Lane::Background`), never on the
//!   actor task. A stage failure stops the run, preserves the stage's error
//!   message verbatim and marks every later stage `Skipped`.
//! - Every admitted stage is a `Reactor::Operation::Operations` entry with a
//!   generational `RequestKey` and a total deadline (`Stage_Spec::Timeout`,
//!   falling back to `Options::Timeout`). `Options::Max_In_Flight` bounds the
//!   permit pool; `Options::Capacity` bounds the command mailbox and
//!   `Options::Completion_Capacity` the completion mailbox.
//! - Single-flight and admission: one run is active at a time. A `Run` whose
//!   plan key matches the live run in the same generation coalesces onto it
//!   (shared report); a different plan is refused as `Busy` and recorded as
//!   `Rejected`. After settlement a new run is admitted. Rejections never start
//!   a stage.
//! - Cancellation/timeout: `Cancel`, `Cancel_All`, `Invalidate`, `Shutdown` and
//!   a zero/expired deadline settle the live operation through `Operations`
//!   (`Cancelled` / `TimedOut`). The owner also flips the run's `Cancel_Token`
//!   so a cooperative stage body can observe cancellation. A synchronous stage
//!   body cannot be preempted: cancellation stops waiting, rejects the late
//!   result and settles the run exactly once.
//! - Stale rejection: `Invalidate` and `Shutdown` increment the session
//!   generation and drain the active run. A completion whose `RequestKey` is no
//!   longer the live stage's key, or whose run generation differs from the
//!   session generation, is recorded `Stale` and never applied.
//! - Read-only check mode: `Run_Mode::Check` refuses a plan containing any
//!   writing stage (`Stage_Kind::Is_Read_Only`) before admitting it, and enters
//!   `Facts::Read_Only` on the blocking worker thread around the stage body, so
//!   a check-mode stage that reaches `Facts::Ensure::Auto`,
//!   `Derivation::Session` or `Validate::Proactor` verifies facts read-only and
//!   never triggers `Rest Fact`. `Run_Mode::Build` is the default and enters no
//!   guard.
//! - Observation: `Handle::Snapshot()` returns the newest immutable `Snapshot`
//!   (`Generation`, `Active`, `Last`, `Closed`, `Counters`, `Ledger`,
//!   `Ledger_Dropped`, `Runtime`); `Handle::Subscribe()` returns the `Latest`
//!   watch receiver. `Latest` coalesces intermediate snapshots; `Sink` receives
//!   every transition event.
//! - Outcomes are a closed vocabulary: `Record_Kind` (`Completed`, `Failed`,
//!   `Cancelled`, `Timed_Out`, `Invalidated`, `Stale`, `Skipped`) with
//!   `Record_Scope` (`Stage`, `Run`, `Control`), bounded by `Options::Ledger`
//!   through `Reactor::Ring` with evictions in `Ledger_Dropped`. `Counters`
//!   cover submitted/completed/failed/cancelled/timed-out/invalidated runs,
//!   started/completed/failed/cancelled/timed-out/invalidated/skipped stages,
//!   coalesced, rejected and stale settlements.
//! - Opt-in: this module exists only behind the `Reactor` Cargo feature, and
//!   `Requested()` gates the consumers on `LAND_REACTOR_BUILD_STAGES` (truthy
//!   `1`/`true`/`on`/`yes`/`enabled`). Off by default, so the synchronous build
//!   pipeline is untouched.
//! - Wiring: `Run_Export` runs the real export hook plan (`resolve`, `derive`,
//!   `compile`, `stage`, `build`, `package`, `verify`, `settle`) through one
//!   session and folds each hook through `Store::Workflow::Procedure::Advance`
//!   exactly like `Build::Driver::Procedure::Run`; `Run_Legacy` runs the real
//!   legacy profile sequence `Prepare -> Execute -> Size -> Package`. Both
//!   return `None` when already inside a Tokio runtime or when the
//!   current-thread runtime cannot be built, so the caller falls back to the
//!   synchronous path.
//! - Distinct-vocabulary contract: `Stage_Kind` is the opt-in coordinator's
//!   lifecycle vocabulary, not a second stage table or ordering owner.
//!   `Build::Order` owns producer/build-order ordering and the Export/Legacy
//!   procedure stage sequences; `Build::Pipeline` owns the 13 semantic
//!   build/regenerate/watch stages and their report. `Stage_Kind` does not
//!   derive labels or order from either: Export hook kinds map from the eight
//!   hooks owned by `Store::Workflow::Procedure::Export_Handlers::Const` via
//!   `From_Hook`; Legacy kinds map from `Build::Order::Pipeline::Legacy` stage
//!   ids via `From_Legacy_Stage` while the order still comes from
//!   `Build::Order::Stages`; `Facts` is a coordinator-only read-only lifecycle
//!   kind and `Named` carries unknown/future steps. Labels (`As_Str`) are
//!   coordinator ledger, plan-key and report labels: overlap with Order stage
//!   ids and the semantic `facts` label is spelling-only, never shared
//!   identity, and labels are never passed to
//!   `Build::Pipeline::Stage::From_ID`. Coordinator `Report` / `Stage_View` /
//!   `Record` / `Event` / `Snapshot` are the lifecycle reporting contract;
//!   `Build::Order::Graph` and `Build::Pipeline::Report` remain the reporting
//!   owners for their DAGs and no JSON/report projection is duplicated here.
//!   `Build::Driver::CLI::Resolve::Build` keeps its single-owner dispatch: sync
//!   legacy stages come from `Build::Order::Stages` and the opt-in path
//!   delegates to `Run_Legacy`; export hooks are owned by
//!   `Export_Handlers::Const` / `Handler_For` for both `Procedure::Run` and
//!   `Run_Export`.
//! - Shutdown: the last external `Handle` sends `Shutdown`; the owner
//!   supersedes the active run, replies to its waiters, drops `Operations`,
//!   aborts the forwarding proactor and releases its self-handle clone so the
//!   actor task drains and ends. `Drop` uses `try_current()` and never panics.
//!
//! ## Limits
//!
//! - `Start` requires a Tokio runtime context (it spawns the actor and the
//!   forwarding proactor), exactly like `Actor::spawn`. `Snapshot()`,
//!   `Subscribe()` and `is_closed()` need no runtime.
//! - `Run_Export` and `Run_Legacy` build a current-thread runtime per call and
//!   are single-flight owners only for callers that share one `Handle`. A
//!   long-lived consumer should keep one `Handle` and call `Handle::Run`.
//! - A cancelled or timed-out synchronous stage body may keep running on its
//!   blocking thread (for example a spawned `cargo` child); the coordinator
//!   discards its result and never applies it, but cannot kill it. The
//!   `Cancel_Token` is advisory and only as cooperative as the stage body.
//! - Stage bodies run on blocking worker threads inside the session's Tokio
//!   runtime context through `Hosted::Execution::Spawn::Blocking`. A helper
//!   that tests `Hosted::Execution::Runtime::Available()` to pick a sync
//!   fallback (for example `Facts::Proactor::Ensure_Sync` or
//!   `Validate::Proactor::Run`) therefore takes that documented sync fallback
//!   inside a stage; the work still runs, unchanged, on the worker thread.
//! - The bounded ledger stores outcome summaries, not stage output bodies; the
//!   per-stage detail is the runner's `Ok(String)` or the error message.
//! - `Run_Legacy` preserves the original typed
//!   `Generator::Runtime::Error::Enum` of a failing `Prepare`/`Execute` stage
//!   through a private error slot; only coordinator-generated refusals (cancel,
//!   timeout, invalidation, admission) surface as `Enum::Refused`. `Run_Export`
//!   already returns `String` errors, so its error text is unchanged.
//! - `MountainComposition::Pipeline::Run` (the build-script emitter sequence
//!   with heterogeneous closures over a shared mutable `Directives`) is not
//!   wired here; it remains synchronous with its existing `Trace` timing. A
//!   future slice can express its ordered steps as a `Plan` of
//!   `Stage_Kind::Named` stages with a runner that owns the shared state.
//! - The session admits one build run at a time because a build holds the store
//!   lock and mutates guarded files; parallel stage execution is deliberately
//!   not offered.

use std::{
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use ::Reactor::{
	Actor::{Outbox, Proactor as ProactorTrait, ReactorHandle, spawn},
	Completion,
	Latest,
	Operations,
	Outcome as Operation_Outcome,
	RequestKey,
	Ring,
	SubmitError,
};
use tokio::sync::oneshot;

/// The typed kind of one build stage in a coordinator plan. This is the
/// opt-in Reactor coordinator's lifecycle vocabulary, not a `Build::Order`
/// procedure stage row and not a `Build::Pipeline::Stage`; labels overlap
/// those owners only in spelling (see the module contract).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Stage_Kind {
	/// Resolve the profile, route, environment and decision rows.
	Resolve,

	/// Verify or refresh the Rest fact snapshot before any consumer reads it.
	Facts,

	/// Derive generated mirrors from their source registries.
	Derive,

	/// Prepare the `Rest/Tree` handoff before a legacy build consumes it.
	Prepare,

	/// Run the legacy build command (`Maintain Legacy -- ...`).
	Execute,

	/// Compile the product tree (for example `Rest server`).
	Compile,

	/// Stage the compiled product for packaging.
	Stage,

	/// Build the Tauri/Cargo product.
	Build,

	/// Package the built artifact.
	Package,

	/// Verify the packaged artifact and the store.
	Verify,

	/// Settle the procedure receipt in the knowledge store.
	Settle,

	/// Report the built part sizes.
	Size,

	/// Any other named stage (for example an unknown export hook or a future
	/// Mountain pipeline stage).
	Named(String),
}

impl Stage_Kind {
	/// The coordinator lifecycle spelling used in ledger rows, plan keys and
	/// reports; not a `Build::Order` stage id or `Build::Pipeline::Stage` id
	/// (label overlap is spelling-only; see the module contract).
	pub fn As_Str(&self) -> &str {
		match self {
			Stage_Kind::Resolve => crate::Build::Order::Stage_Resolve,

			Stage_Kind::Facts => "facts",

			Stage_Kind::Derive => crate::Build::Order::Stage_Derive,

			Stage_Kind::Prepare => crate::Build::Order::Stage_Prepare,

			Stage_Kind::Execute => crate::Build::Order::Stage_Execute,

			Stage_Kind::Compile => crate::Build::Order::Stage_Compile,

			Stage_Kind::Stage => crate::Build::Order::Stage_Stage,

			Stage_Kind::Build => crate::Build::Order::Stage_Build,

			Stage_Kind::Package => crate::Build::Order::Stage_Package,

			Stage_Kind::Verify => crate::Build::Order::Stage_Verify,

			Stage_Kind::Settle => crate::Build::Order::Stage_Settle,

			Stage_Kind::Size => crate::Build::Order::Stage_Size,

			Stage_Kind::Named(Name) => Name.as_str(),
		}
	}

	/// Map one export hook name owned by
	/// `Store::Workflow::Procedure::Export_Handlers::Const` to its coordinator
	/// lifecycle kind; `None` when the name is not one of the eight export
	/// hooks (for example `facts`, `extract-facts`, or a legacy stage id).
	pub fn From_Hook(Hook: &str) -> Option<Self> {
		if !Store::Workflow::Procedure::Export_Handlers::Const.contains(&Hook) {
			return None;
		}

		match Hook {
			crate::Build::Order::Stage_Resolve => Some(Stage_Kind::Resolve),

			crate::Build::Order::Stage_Derive => Some(Stage_Kind::Derive),

			crate::Build::Order::Stage_Compile => Some(Stage_Kind::Compile),

			crate::Build::Order::Stage_Stage => Some(Stage_Kind::Stage),

			crate::Build::Order::Stage_Build => Some(Stage_Kind::Build),

			crate::Build::Order::Stage_Package => Some(Stage_Kind::Package),

			crate::Build::Order::Stage_Verify => Some(Stage_Kind::Verify),

			crate::Build::Order::Stage_Settle => Some(Stage_Kind::Settle),

			_ => None,
		}
	}

	/// Map one `Build::Order::Pipeline::Legacy` stage id to its coordinator
	/// lifecycle kind; `None` for Export stages, hooks, semantic Pipeline stage
	/// ids and unknown names. `Run_Legacy` maps the ordered `Build::Order`
	/// stages through this helper; the order itself is never duplicated here.
	pub fn From_Legacy_Stage(ID: &str) -> Option<Self> {
		if ID == crate::Build::Order::Stage_Prepare {
			Some(Stage_Kind::Prepare)
		} else if ID == crate::Build::Order::Stage_Execute {
			Some(Stage_Kind::Execute)
		} else if ID == crate::Build::Order::Stage_Size {
			Some(Stage_Kind::Size)
		} else if ID == crate::Build::Order::Stage_Package {
			Some(Stage_Kind::Package)
		} else {
			None
		}
	}

	/// Whether a stage of this kind is read-only, so `Run_Mode::Check` may
	/// admit it. Unknown `Named` stages are treated as writing.
	pub fn Is_Read_Only(&self) -> bool {
		matches!(
			self,
			Stage_Kind::Resolve
				| Stage_Kind::Facts
				| Stage_Kind::Derive
				| Stage_Kind::Verify
				| Stage_Kind::Size
		)
	}
}

/// One stage row of a `Plan`: its kind, its display name (the plan step id or
/// a short label) and an optional per-stage deadline override.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage_Spec {
	pub Kind: Stage_Kind,

	pub Name: String,

	/// Per-stage deadline; `None` uses `Options::Timeout`.
	pub Timeout: Option<Duration>,
}

impl Stage_Spec {
	/// Build one stage row with the session deadline.
	pub fn New(Kind: Stage_Kind, Name: impl Into<String>) -> Self {
		Stage_Spec { Kind, Name: Name.into(), Timeout: None }
	}

	/// Set this stage's own deadline.
	pub fn With_Timeout(mut self, Timeout: Duration) -> Self {
		self.Timeout = Some(Timeout);

		self
	}
}

/// An ordered coordinator lifecycle plan. The caller supplies the order
/// (`Build::Order::Stages` for Legacy, the export procedure plan for Export);
/// this type only fingerprints the `Stage_Kind`/name/timeout rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
	pub Stages: Vec<Stage_Spec>,
}

impl Plan {
	/// Build a plan from ordered stage rows.
	pub fn New(Stages: Vec<Stage_Spec>) -> Self { Plan { Stages } }

	/// Build a one-stage plan.
	pub fn Single(Kind: Stage_Kind, Name: impl Into<String>) -> Self {
		Plan { Stages: vec![Stage_Spec::New(Kind, Name)] }
	}

	/// Stable fingerprint of the plan's ordered stages; identical plans share
	/// one live run through single-flight.
	pub fn Key(&self) -> String {
		{
			let Eliminated: Vec<String> = self
				.Stages
				.iter()
				.map(|Each| {
					format!(
						"{}:{}:{:?}",
						Each.Kind.As_Str(),
						Each.Name,
						Each.Timeout
					)
				})
				.collect();

			Eliminated
		}
		.join("|")
	}

	/// The first stage that is not read-only, if any.
	pub fn First_Writing_Stage(&self) -> Option<&Stage_Spec> {
		self.Stages.iter().find(|Each| !Each.Kind.Is_Read_Only())
	}
}

/// Whether a run may write (a real build) or must stay read-only (a check).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run_Mode {
	/// A real build run; stage bodies may write.
	Build,

	/// A read-only check run: writing stages are refused before admission and
	/// stage bodies run under the thread-local `Facts::Read_Only` guard.
	Check,
}

/// Cooperative cancellation flag owned by one run and handed to each stage
/// body through `Invocation::Token`.
#[derive(Clone, Debug, Default)]
pub struct Cancel_Token {
	Flag: Arc<AtomicBool>,
}

impl Cancel_Token {
	/// A fresh, uncancelled token.
	pub fn New() -> Self { Cancel_Token::default() }

	/// Request cancellation; idempotent.
	pub fn Cancel(&self) { self.Flag.store(true, Ordering::SeqCst); }

	/// Whether cancellation has been requested.
	pub fn Is_Cancelled(&self) -> bool { self.Flag.load(Ordering::SeqCst) }
}

/// One stage invocation handed to the runner on its blocking worker thread.
#[derive(Clone)]
pub struct Invocation {
	pub Run: u64,

	pub Generation: u64,

	pub Plan: Arc<Plan>,

	pub Index: usize,

	pub Stage: Stage_Spec,

	pub Mode: Run_Mode,

	pub Token: Cancel_Token,
}

/// A stage body: run one stage invocation on a blocking worker thread and
/// return its detail (`Ok`) or its error message (`Err`).
pub type Runner =
	Arc<dyn Fn(&Invocation) -> Result<String, String> + Send + Sync + 'static>;

/// Bounds, deadline and ledger capacity of one coordinator session.
#[derive(Clone, Debug)]
pub struct Options {
	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum admitted stage operations holding an `Operations` permit
	/// (clamped `1..=64`).
	pub Max_In_Flight: usize,

	/// Default per-stage deadline when `Stage_Spec::Timeout` is `None` (six
	/// hours; a cold release build can exceed one hour).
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

			Max_In_Flight: 1,

			Timeout: Duration::from_secs(6 * 3600),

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
}

/// Lifecycle counters of one session, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	pub Runs_Submitted: u64,

	pub Runs_Completed: u64,

	pub Runs_Failed: u64,

	pub Runs_Cancelled: u64,

	pub Runs_Timed_Out: u64,

	pub Runs_Invalidated: u64,

	pub Stages_Started: u64,

	pub Stages_Completed: u64,

	pub Stages_Failed: u64,

	pub Stages_Cancelled: u64,

	pub Stages_Timed_Out: u64,

	pub Stages_Invalidated: u64,

	pub Stages_Skipped: u64,

	/// Duplicate runs that joined an existing in-flight run with the same plan
	/// key in the same generation.
	pub Coalesced: u64,

	/// Admissions refused because the session was busy, closed, at capacity or
	/// asked to run a writing stage in `Run_Mode::Check`.
	pub Rejected: u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale: u64,
}

/// What one ledger row describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record_Scope {
	/// One stage settlement.
	Stage,

	/// One run settlement.
	Run,

	/// A control-plane event such as a stale completion.
	Control,
}

/// Closed outcome vocabulary of one ledger record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record_Kind {
	/// The stage or run completed successfully.
	Completed,

	/// The stage or run failed.
	Failed,

	/// The stage or run was cancelled.
	Cancelled,

	/// The stage or run exceeded its deadline.
	Timed_Out,

	/// The stage or run was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer live.
	Stale,

	/// A later stage was not started because an earlier stage did not
	/// complete.
	Skipped,
}

/// One bounded outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	pub Run: u64,

	pub Generation: u64,

	pub Plan_Key: String,

	pub Scope: Record_Scope,

	pub Stage: Option<Stage_Kind>,

	pub Index: Option<usize>,

	pub Name: String,

	pub Op: Option<RequestKey>,

	pub Outcome: Record_Kind,

	pub Detail: Option<String>,

	pub Duration_Ms: u64,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
	Run_Started {
		Run: u64,

		Generation: u64,

		Plan_Key: String,

		Stages: Vec<Stage_Kind>,
	},

	Stage_Started {
		Run: u64,

		Generation: u64,

		Index: usize,

		Kind: Stage_Kind,

		Name: String,

		Op: RequestKey,
	},

	Stage_Settled {
		Run: u64,

		Generation: u64,

		Index: usize,

		Kind: Stage_Kind,

		Name: String,

		Op: Option<RequestKey>,

		Outcome: Record_Kind,

		Duration_Ms: u64,

		Detail: Option<String>,
	},

	Run_Settled {
		Run: u64,

		Generation: u64,

		Outcome: Run_Outcome,

		Duration_Ms: u64,

		Message: Option<String>,
	},

	Coalesced {
		Run: u64,

		Plan_Key: String,
	},

	Rejected {
		Plan_Key: String,

		Reason: Reject_Reason,
	},

	Stale {
		Op: RequestKey,
	},

	Invalidated {
		Generation: u64,

		Superseded: bool,
	},

	Shutdown {
		Cancelled: bool,
	},
}

/// Why an admission was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject_Reason {
	/// Another plan is active in this session.
	Busy,

	/// The session is closed or shut down.
	Closed,

	/// The permit pool refused the stage operation.
	Capacity,

	/// `Run_Mode::Check` was asked to run a stage that is not read-only.
	Not_Read_Only,
}

/// The lifecycle state of one stage inside a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage_State {
	Pending,

	Running,

	Completed,

	Failed,

	Cancelled,

	Timed_Out,

	Invalidated,

	/// Not started because an earlier stage failed, was cancelled, timed out
	/// or was invalidated.
	Skipped,
}

impl Stage_State {
	/// Whether the stage reached a final state.
	pub fn Is_Terminal(self) -> bool {
		!matches!(self, Stage_State::Pending | Stage_State::Running)
	}
}

/// The outcome of one run as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run_Outcome {
	Running,

	Completed,

	Failed,

	Cancelled,

	Timed_Out,

	Invalidated,
}

/// Closed error vocabulary returned by `Handle::Run*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error_Kind {
	/// A stage body returned an error.
	Failed,

	/// The live stage or run was cancelled.
	Cancelled,

	/// The live stage exceeded its deadline.
	Timed_Out,

	/// The live run was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A different plan is already active.
	Busy,

	/// The permit pool refused admission or the session was closed.
	Rejected,

	/// The session is closed or shut down.
	Closed,

	/// `Run_Mode::Check` refused a writing stage.
	Not_Read_Only,
}

/// Why a run request did not complete successfully.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run_Error {
	pub Kind: Error_Kind,

	pub Stage: Option<Stage_Kind>,

	pub Message: String,
}

impl Run_Error {
	fn Closed() -> Self {
		Run_Error {
			Kind: Error_Kind::Closed,

			Stage: None,

			Message: String::from("build coordinator is shut down"),
		}
	}

	fn Dropped() -> Self {
		Run_Error {
			Kind: Error_Kind::Closed,

			Stage: None,

			Message: String::from("build coordinator dropped the request"),
		}
	}
}

impl std::fmt::Display for Run_Error {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Message)
	}
}

/// One stage as seen through `Handle::Snapshot()` / `Handle::Subscribe()`.
/// `Kind` is the coordinator lifecycle kind and `Name` is the caller's plan
/// step id (a `Build::Order` stage id for Legacy, a procedure step id for
/// Export).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage_View {
	pub Index: usize,

	pub Kind: Stage_Kind,

	pub Name: String,

	pub State: Stage_State,

	/// The generational operation key once the stage started; `None` while
	/// pending or skipped.
	pub Op: Option<RequestKey>,

	pub Detail: Option<String>,

	pub Duration_Ms: Option<u64>,
}

/// One run as seen through `Handle::Snapshot()` / `Handle::Subscribe()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run_View {
	pub Run: u64,

	pub Generation: u64,

	pub Plan_Key: String,

	pub Outcome: Run_Outcome,

	/// The current stage index while running; `None` after settlement.
	pub Current: Option<usize>,

	pub Stages: Vec<Stage_View>,

	/// Number of callers coalesced onto this run, including the first.
	pub Waiters: usize,

	pub Duration_Ms: u64,

	pub Message: Option<String>,
}

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	pub Generation: u64,

	/// The live run, when one is active.
	pub Active: Option<Run_View>,

	/// The most recently settled run, kept for post-run inspection.
	pub Last: Option<Run_View>,

	pub Closed: bool,

	pub Counters: Counters,

	/// Retained ledger rows, oldest first.
	pub Ledger: Vec<Record>,

	/// Cumulative ledger evictions.
	pub Ledger_Dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime: Option<::Reactor::MetricsSnapshot>,
}

/// The typed result of one completed run: the coordinator lifecycle reporting
/// contract (`Plan_Key`, `Outcome`, per-stage `Stage_View`s, `Duration_Ms`).
/// `Build::Order::Graph` and `Build::Pipeline::Report` remain the reporting
/// owners for the build-order and semantic stage DAGs; this report adds no
/// second JSON/wire format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
	pub Run: u64,

	pub Generation: u64,

	pub Plan_Key: String,

	pub Outcome: Run_Outcome,

	pub Stages: Vec<Stage_View>,

	pub Duration_Ms: u64,
}

/// Typed commands accepted by the session actor.
pub enum Command {
	Run {
		Plan: Arc<Plan>,

		Key: String,

		Mode: Run_Mode,

		Reply: oneshot::Sender<Result<Report, Run_Error>>,
	},

	Cancel {
		Op: RequestKey,

		Reply: oneshot::Sender<bool>,
	},

	Cancel_All {
		Reply: oneshot::Sender<usize>,
	},

	Invalidate {
		Reply: oneshot::Sender<u64>,
	},

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<String, String>),

	/// Internal graceful shutdown sent by the last external handle.
	Shutdown,
}

/// One active run owned by the session actor.
struct Run_State {
	Run: u64,

	Generation: u64,

	Plan_Key: String,

	Plan: Arc<Plan>,

	Mode: Run_Mode,

	Token: Cancel_Token,

	Stages: Vec<Stage_State>,

	Ops: Vec<Option<RequestKey>>,

	Details: Vec<Option<String>>,

	Durations: Vec<Option<u64>>,

	Current: usize,

	Current_Op: Option<RequestKey>,

	Stage_Started: Option<Duration>,

	Started: Duration,

	Outcome: Run_Outcome,

	Message: Option<String>,

	Waiters: Vec<oneshot::Sender<Result<Report, Run_Error>>>,
}

impl Run_State {
	/// Project the owned state into an immutable view.
	fn View(&self, Now: Duration) -> Run_View {
		let Stages: Vec<Stage_View> = self
			.Plan
			.Stages
			.iter()
			.enumerate()
			.map(|(Index, Spec)| {
				Stage_View {
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					State: self.Stages[Index],
					Op: self.Ops[Index],
					Detail: self.Details[Index].clone(),
					Duration_Ms: self.Durations[Index],
				}
			})
			.collect();

		Run_View {
			Run: self.Run,

			Generation: self.Generation,

			Plan_Key: self.Plan_Key.clone(),

			Outcome: self.Outcome,

			Current: match self.Outcome {
				Run_Outcome::Running => Some(self.Current),

				_ => None,
			},

			Stages,

			Waiters: self.Waiters.len(),

			Duration_Ms: Now.saturating_sub(self.Started).as_millis() as u64,

			Message: self.Message.clone(),
		}
	}
}

type Actor_Slot = Arc<Mutex<Option<ReactorHandle<Command>>>>;

fn Slot_Lock(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

/// Mark every still-pending stage from `From` onward `Skipped` and return how
/// many were marked.
fn Mark_Skipped(Active: &mut Run_State, From: usize) -> u64 {
	let mut Count = 0u64;

	for Index in From..Active.Stages.len() {
		if Active.Stages[Index] == Stage_State::Pending {
			Active.Stages[Index] = Stage_State::Skipped;

			Count += 1;
		}
	}

	Count
}

/// Forwards `Operations` completions into the session actor's bounded mailbox.
struct Forward;

impl ProactorTrait for Forward {
	type Completion = Completion<String, String>;

	type Event = Completion<String, String>;

	fn completed(
		&mut self,

		Completion: Self::Completion,

		out: &mut Outbox<Self::Event>,
	) {
		out.push(Completion);
	}
}

/// The single owner of build-stage session state.
struct Owner {
	Options: Options,

	Clock: Arc<dyn Hosted::Time::Clock>,

	Runner: Runner,

	Operations: Option<Operations<String, String>>,

	Forward_Task: Option<tokio::task::JoinHandle<()>>,

	Actor_Slot: Actor_Slot,

	View: Latest<Arc<Snapshot>>,

	Active: Option<Run_State>,

	Last: Option<Run_View>,

	Next_Run: u64,

	Generation: u64,

	Ledger: Ring<Record>,

	Counters: Counters,

	Closed: bool,
}

impl Owner {
	/// Publish a fresh immutable view after every state transition.
	fn Publish(&self) {
		let Snapshot = Snapshot {
			Generation: self.Generation,

			Active: self
				.Active
				.as_ref()
				.map(|Each| Each.View(self.Clock.Uptime())),

			Last: self.Last.clone(),

			Closed: self.Closed,

			Counters: self.Counters,

			Ledger: self.Ledger.iter().cloned().collect(),

			Ledger_Dropped: self.Ledger.dropped(),

			Runtime: self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}

	/// Append one row to the bounded outcome ledger.
	fn Record(&mut self, Record: Record) { let _ = self.Ledger.push(Record); }

	/// Record a completion that no live run (or no live generation) owns.
	fn Stale_Completion(&mut self, Op: RequestKey, out: &mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record(Record {
			Run: 0,
			Generation: self.Generation,
			Plan_Key: String::new(),
			Scope: Record_Scope::Control,
			Stage: None,
			Index: None,
			Name: String::new(),
			Op: Some(Op),
			Outcome: Record_Kind::Stale,
			Detail: Some(String::from(
				"completion for a stale or unknown operation",
			)),
			Duration_Ms: 0,
		});

		out.push(Event::Stale { Op });

		self.Publish();
	}

	/// Mark the current stage in a non-completed terminal state, skip every
	/// later pending stage and return the skipped count.
	fn Fail_Stage(
		&mut self,

		Index: usize,

		State: Stage_State,

		Detail: String,

		Duration_Ms: u64,
	) -> u64 {
		match self.Active.as_mut() {
			Some(Active) => {
				Active.Stages[Index] = State;

				Active.Details[Index] = Some(Detail);

				Active.Durations[Index] = Some(Duration_Ms);

				Active.Current_Op = None;

				Active.Stage_Started = None;

				Mark_Skipped(Active, Index + 1)
			},

			None => 0,
		}
	}

	/// Admit one run, coalesce it onto the live run for the same plan key, or
	/// refuse it explicitly (busy, closed, writing stage in check mode).
	fn Run(
		&mut self,

		Plan: Arc<Plan>,

		Key: String,

		Mode: Run_Mode,

		Reply: oneshot::Sender<Result<Report, Run_Error>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected {
				Plan_Key: Key,
				Reason: Reject_Reason::Closed,
			});

			self.Publish();

			let _ = Reply.send(Err(Run_Error::Closed()));

			return;
		}

		let Active_Info = self.Active.as_ref().map(|Active| {
			(
				Active.Run,
				Active.Plan_Key.clone(),
				Active.Generation,
				Active.Outcome,
			)
		});

		if let Some((
			Active_Run,
			Active_Key,
			Active_Generation,
			Active_Outcome,
		)) = Active_Info
		{
			if Active_Key == Key
				&& Active_Generation == self.Generation
				&& Active_Outcome == Run_Outcome::Running
			{
				if let Some(Active) = self.Active.as_mut() {
					Active.Waiters.push(Reply);
				}

				self.Counters.Coalesced += 1;

				out.push(Event::Coalesced { Run: Active_Run, Plan_Key: Key });

				self.Publish();

				return;
			}

			self.Counters.Rejected += 1;

			out.push(Event::Rejected {
				Plan_Key: Key.clone(),
				Reason: Reject_Reason::Busy,
			});

			self.Publish();

			let _ = Reply.send(Err(Run_Error {
				Kind:Error_Kind::Busy,
				Stage:None,
				Message:format!(
					"build coordinator is busy with run {Active_Run} ({Active_Key}); retry after it settles"
				),
			}));

			return;
		}

		if Mode == Run_Mode::Check {
			if let Some(Spec) = Plan.First_Writing_Stage() {
				let Message = format!(
					"build coordinator Check mode refuses writing stage `{}`",
					Spec.Name
				);

				self.Counters.Rejected += 1;

				out.push(Event::Rejected {
					Plan_Key: Key,
					Reason: Reject_Reason::Not_Read_Only,
				});

				self.Publish();

				let _ = Reply.send(Err(Run_Error {
					Kind: Error_Kind::Not_Read_Only,
					Stage: Some(Spec.Kind.clone()),
					Message,
				}));

				return;
			}
		}

		self.Next_Run += 1;

		let Run = self.Next_Run;

		let Count = Plan.Stages.len();

		self.Active = Some(Run_State {
			Run,
			Generation: self.Generation,
			Plan_Key: Key.clone(),
			Plan: Arc::clone(&Plan),
			Mode,
			Token: Cancel_Token::New(),
			Stages: vec![Stage_State::Pending; Count],
			Ops: vec![None; Count],
			Details: vec![None; Count],
			Durations: vec![None; Count],
			Current: 0,
			Current_Op: None,
			Stage_Started: None,
			Started: self.Clock.Uptime(),
			Outcome: Run_Outcome::Running,
			Message: None,
			Waiters: vec![Reply],
		});

		self.Counters.Runs_Submitted += 1;

		out.push(Event::Run_Started {
			Run,
			Generation: self.Generation,
			Plan_Key: Key,
			Stages: {
				let Eliminated: Vec<Stage_Kind> =
					Plan.Stages.iter().map(|Each| Each.Kind.clone()).collect();

				Eliminated
			},
		});

		self.Publish();

		self.Start_Current(out);
	}

	/// Start the current stage of the active run, or finish the run when every
	/// stage completed.
	fn Start_Current(&mut self, out: &mut Outbox<Event>) {
		let Progress = match self.Active.as_ref() {
			Some(Active) if Active.Outcome == Run_Outcome::Running => {
				Some((Active.Current, Active.Plan.Stages.len()))
			},

			_ => None,
		};

		let Some((Index, Total)) = Progress else {
			return;
		};

		if Index >= Total {
			self.Complete_Run(out);

			return;
		}

		let (Spec, Run, Generation, Plan_Key, Mode, Plan, Token) =
			match self.Active.as_ref() {
				Some(Active) => {
					(
						Active.Plan.Stages[Index].clone(),
						Active.Run,
						Active.Generation,
						Active.Plan_Key.clone(),
						Active.Mode,
						Arc::clone(&Active.Plan),
						Active.Token.clone(),
					)
				},

				None => return,
			};

		if Token.Is_Cancelled() {
			let Message = format!("build stage `{}` was cancelled", Spec.Name);

			let Skipped = self.Fail_Stage(
				Index,
				Stage_State::Cancelled,
				Message.clone(),
				0,
			);

			self.Counters.Stages_Cancelled += 1;

			self.Counters.Stages_Skipped += Skipped;

			self.Record(Record {
				Run,
				Generation,
				Plan_Key,
				Scope: Record_Scope::Stage,
				Stage: Some(Spec.Kind.clone()),
				Index: Some(Index),
				Name: Spec.Name.clone(),
				Op: None,
				Outcome: Record_Kind::Cancelled,
				Detail: Some(Message.clone()),
				Duration_Ms: 0,
			});

			out.push(Event::Stage_Settled {
				Run,
				Generation,
				Index,
				Kind: Spec.Kind.clone(),
				Name: Spec.Name.clone(),
				Op: None,
				Outcome: Record_Kind::Cancelled,
				Duration_Ms: 0,
				Detail: Some(Message.clone()),
			});

			self.Fail_Run(
				Run_Outcome::Cancelled,
				Some(Index),
				Record_Kind::Cancelled,
				Error_Kind::Cancelled,
				Message,
				out,
			);

			return;
		}

		let Some(Operations) = self.Operations.clone() else {
			let Message = String::from("build coordinator is shut down");

			let Skipped =
				self.Fail_Stage(Index, Stage_State::Failed, Message.clone(), 0);

			self.Counters.Rejected += 1;

			self.Counters.Stages_Failed += 1;

			self.Counters.Stages_Skipped += Skipped;

			out.push(Event::Rejected {
				Plan_Key,
				Reason: Reject_Reason::Closed,
			});

			self.Fail_Run(
				Run_Outcome::Failed,
				Some(Index),
				Record_Kind::Failed,
				Error_Kind::Closed,
				Message,
				out,
			);

			return;
		};

		let Task_Runner = Arc::clone(&self.Runner);

		let Invocation = Invocation {
			Run,

			Generation,

			Plan,

			Index,

			Stage: Spec.clone(),

			Mode,

			Token,
		};

		let Future = async move {
			let Task = Hosted::Execution::Spawn::Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,
				move || {
					if Invocation.Mode == Run_Mode::Check {
						let _Read_Only = ::Facts::Read_Only::Enter();

						Task_Runner(&Invocation)
					} else {
						Task_Runner(&Invocation)
					}
				},
			)
			.await;

			Task.await
				.map_err(|Why| format!("build stage worker failed: {Why}"))?
		};

		let Timeout = Spec.Timeout.unwrap_or(self.Options.Timeout);

		match Operations.try_submit_timeout(Future, Timeout) {
			Ok(Handle) => {
				let Op = Handle.key();

				// The session tracks settlement by RequestKey; detaching keeps
				// the operation running for the proactor without an armed
				// caller handle.
				Handle.detach();

				if let Some(Active) = self.Active.as_mut() {
					Active.Stages[Index] = Stage_State::Running;

					Active.Ops[Index] = Some(Op);

					Active.Current_Op = Some(Op);

					Active.Stage_Started = Some(self.Clock.Uptime());
				}

				self.Counters.Stages_Started += 1;

				out.push(Event::Stage_Started {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op,
				});

				self.Publish();
			},

			Err(SubmitError::Overloaded(_)) => {
				let Message = format!(
					"build coordinator is at capacity ({} in flight); retry later",
					self.Options.Max_In_Flight
				);

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Failed,
					Message.clone(),
					0,
				);

				self.Counters.Rejected += 1;

				self.Counters.Stages_Failed += 1;

				self.Counters.Stages_Skipped += Skipped;

				out.push(Event::Rejected {
					Plan_Key,
					Reason: Reject_Reason::Capacity,
				});

				self.Fail_Run(
					Run_Outcome::Failed,
					Some(Index),
					Record_Kind::Failed,
					Error_Kind::Rejected,
					Message,
					out,
				);
			},

			Err(SubmitError::Closed(_)) => {
				let Message = String::from("build coordinator is shut down");

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Failed,
					Message.clone(),
					0,
				);

				self.Counters.Rejected += 1;

				self.Counters.Stages_Failed += 1;

				self.Counters.Stages_Skipped += Skipped;

				out.push(Event::Rejected {
					Plan_Key,
					Reason: Reject_Reason::Closed,
				});

				self.Fail_Run(
					Run_Outcome::Failed,
					Some(Index),
					Record_Kind::Failed,
					Error_Kind::Closed,
					Message,
					out,
				);
			},
		}
	}

	/// Settle the active run as completed and reply with its typed report.
	fn Complete_Run(&mut self, out: &mut Outbox<Event>) {
		let Some(mut Active) = self.Active.take() else {
			return;
		};

		Active.Outcome = Run_Outcome::Completed;

		Active.Current_Op = None;

		Active.Stage_Started = None;

		let View = Active.View(self.Clock.Uptime());

		let Duration_Ms = View.Duration_Ms;

		self.Counters.Runs_Completed += 1;

		self.Record(Record {
			Run: Active.Run,
			Generation: Active.Generation,
			Plan_Key: Active.Plan_Key.clone(),
			Scope: Record_Scope::Run,
			Stage: None,
			Index: None,
			Name: String::from("run"),
			Op: None,
			Outcome: Record_Kind::Completed,
			Detail: None,
			Duration_Ms,
		});

		out.push(Event::Run_Settled {
			Run: Active.Run,
			Generation: Active.Generation,
			Outcome: Run_Outcome::Completed,
			Duration_Ms,
			Message: None,
		});

		let Report = Report {
			Run: Active.Run,

			Generation: Active.Generation,

			Plan_Key: Active.Plan_Key.clone(),

			Outcome: Run_Outcome::Completed,

			Stages: View.Stages.clone(),

			Duration_Ms,
		};

		for Waiter in Active.Waiters.drain(..) {
			let _ = Waiter.send(Ok(Report.clone()));
		}

		self.Last = Some(View);

		self.Publish();
	}

	/// Settle the active run in a non-completed outcome, record its ledger row
	/// and event, reply to every waiter and keep the final view in `Last`.
	fn Fail_Run(
		&mut self,

		Outcome: Run_Outcome,

		Failed_Stage: Option<usize>,

		Kind: Record_Kind,

		Error_Kind_Value: Error_Kind,

		Message: String,

		out: &mut Outbox<Event>,
	) {
		let Some(mut Active) = self.Active.take() else {
			return;
		};

		Active.Outcome = Outcome;

		Active.Current_Op = None;

		Active.Stage_Started = None;

		Active.Message = Some(Message.clone());

		let View = Active.View(self.Clock.Uptime());

		let Duration_Ms = View.Duration_Ms;

		match Outcome {
			Run_Outcome::Failed => self.Counters.Runs_Failed += 1,

			Run_Outcome::Cancelled => self.Counters.Runs_Cancelled += 1,

			Run_Outcome::Timed_Out => self.Counters.Runs_Timed_Out += 1,

			Run_Outcome::Invalidated => self.Counters.Runs_Invalidated += 1,

			_ => {},
		}

		let Stage = Failed_Stage
			.and_then(|Index| Active.Plan.Stages.get(Index))
			.map(|Each| Each.Kind.clone());

		self.Record(Record {
			Run: Active.Run,
			Generation: Active.Generation,
			Plan_Key: Active.Plan_Key.clone(),
			Scope: Record_Scope::Run,
			Stage: Stage.clone(),
			Index: Failed_Stage,
			Name: String::from("run"),
			Op: None,
			Outcome: Kind,
			Detail: Some(Message.clone()),
			Duration_Ms,
		});

		out.push(Event::Run_Settled {
			Run: Active.Run,
			Generation: Active.Generation,
			Outcome,
			Duration_Ms,
			Message: Some(Message.clone()),
		});

		let Error = Run_Error { Kind: Error_Kind_Value, Stage, Message };

		for Waiter in Active.Waiters.drain(..) {
			let _ = Waiter.send(Err(Error.clone()));
		}

		self.Last = Some(View);

		self.Publish();
	}

	/// Apply one `Operations` settlement to the live stage. Stale completions
	/// (wrong key or wrong generation) are recorded and never applied.
	fn On_Completed(
		&mut self,

		Op: RequestKey,

		Outcome: Operation_Outcome<String, String>,

		out: &mut Outbox<Event>,
	) {
		let Matches = match self.Active.as_ref() {
			Some(Active) => {
				Active.Outcome == Run_Outcome::Running
					&& Active.Generation == self.Generation
					&& Active.Current_Op == Some(Op)
			},

			None => false,
		};

		if !Matches {
			self.Stale_Completion(Op, out);

			return;
		}

		let (Index, Spec, Run, Generation, Plan_Key, Timeout, Duration_Ms) =
			match self.Active.as_ref() {
				Some(Active) => {
					let Index = Active.Current;

					let Spec = Active.Plan.Stages[Index].clone();

					let Timeout = Spec.Timeout.unwrap_or(self.Options.Timeout);

					let Duration_Ms = Active
						.Stage_Started
						.map(|Started| {
							self.Clock
								.Uptime()
								.saturating_sub(Started)
								.as_millis() as u64
						})
						.unwrap_or(0);

					(
						Index,
						Spec,
						Active.Run,
						Active.Generation,
						Active.Plan_Key.clone(),
						Timeout,
						Duration_Ms,
					)
				},

				None => {
					self.Stale_Completion(Op, out);

					return;
				},
			};

		match Outcome {
			Operation_Outcome::Completed(Detail) => {
				if let Some(Active) = self.Active.as_mut() {
					Active.Stages[Index] = Stage_State::Completed;

					Active.Details[Index] = Some(Detail.clone());

					Active.Durations[Index] = Some(Duration_Ms);

					Active.Current_Op = None;

					Active.Stage_Started = None;

					Active.Current += 1;
				}

				self.Counters.Stages_Completed += 1;

				self.Record(Record {
					Run,
					Generation,
					Plan_Key,
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Completed,
					Detail: Some(Detail.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Completed,
					Duration_Ms,
					Detail: Some(Detail),
				});

				self.Publish();

				self.Start_Current(out);
			},

			Operation_Outcome::Failed(Why)
			| Operation_Outcome::Degraded(Why) => {
				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Failed,
					Why.clone(),
					Duration_Ms,
				);

				self.Counters.Stages_Failed += 1;

				self.Counters.Stages_Skipped += Skipped;

				self.Record(Record {
					Run,
					Generation,
					Plan_Key,
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Failed,
					Detail: Some(Why.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Failed,
					Duration_Ms,
					Detail: Some(Why.clone()),
				});

				self.Fail_Run(
					Run_Outcome::Failed,
					Some(Index),
					Record_Kind::Failed,
					Error_Kind::Failed,
					Why,
					out,
				);
			},

			Operation_Outcome::Cancelled => {
				let Message =
					format!("build stage `{}` was cancelled", Spec.Name);

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Cancelled,
					Message.clone(),
					Duration_Ms,
				);

				self.Counters.Stages_Cancelled += 1;

				self.Counters.Stages_Skipped += Skipped;

				self.Record(Record {
					Run,
					Generation,
					Plan_Key,
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Cancelled,
					Detail: Some(Message.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Cancelled,
					Duration_Ms,
					Detail: Some(Message.clone()),
				});

				self.Fail_Run(
					Run_Outcome::Cancelled,
					Some(Index),
					Record_Kind::Cancelled,
					Error_Kind::Cancelled,
					Message,
					out,
				);
			},

			Operation_Outcome::TimedOut => {
				let Message = format!(
					"build stage `{}` exceeded the {:?} deadline",
					Spec.Name, Timeout
				);

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Timed_Out,
					Message.clone(),
					Duration_Ms,
				);

				self.Counters.Stages_Timed_Out += 1;

				self.Counters.Stages_Skipped += Skipped;

				self.Record(Record {
					Run,
					Generation,
					Plan_Key,
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Timed_Out,
					Detail: Some(Message.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Timed_Out,
					Duration_Ms,
					Detail: Some(Message.clone()),
				});

				self.Fail_Run(
					Run_Outcome::Timed_Out,
					Some(Index),
					Record_Kind::Timed_Out,
					Error_Kind::Timed_Out,
					Message,
					out,
				);
			},
		}
	}

	/// Supersede the live run (`Invalidate` or `Shutdown`): settle its waiters,
	/// mark the running stage `Invalidated`, skip later stages and cancel the
	/// live operation. Returns whether a run was superseded.
	fn Supersede(
		&mut self,

		Reason: &str,

		Kind: Record_Kind,

		Outcome: Run_Outcome,

		Error_Kind_Value: Error_Kind,

		out: &mut Outbox<Event>,
	) -> bool {
		let Some(mut Active) = self.Active.take() else {
			return false;
		};

		Active.Token.Cancel();

		let Index = Active.Current;

		let Spec = Active.Plan.Stages.get(Index).cloned();

		let Op = Active.Current_Op.take();

		let Duration_Ms = Active
			.Stage_Started
			.take()
			.map(|Started| {
				self.Clock.Uptime().saturating_sub(Started).as_millis() as u64
			})
			.unwrap_or(0);

		let mut Skipped = 0u64;

		if let Some(Spec) = &Spec {
			if Active.Stages.get(Index).copied() == Some(Stage_State::Running) {
				Active.Stages[Index] = Stage_State::Invalidated;

				Active.Details[Index] = Some(Reason.to_string());

				Active.Durations[Index] = Some(Duration_Ms);

				Skipped = Mark_Skipped(&mut Active, Index + 1);

				self.Counters.Stages_Invalidated += 1;

				self.Record(Record {
					Run: Active.Run,
					Generation: Active.Generation,
					Plan_Key: Active.Plan_Key.clone(),
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op,
					Outcome: Kind,
					Detail: Some(Reason.to_string()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run: Active.Run,
					Generation: Active.Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op,
					Outcome: Kind,
					Duration_Ms,
					Detail: Some(Reason.to_string()),
				});
			}
		}

		self.Counters.Stages_Skipped += Skipped;

		Active.Outcome = Outcome;

		Active.Current_Op = None;

		Active.Stage_Started = None;

		Active.Message = Some(Reason.to_string());

		let View = Active.View(self.Clock.Uptime());

		let Total_Duration_Ms = View.Duration_Ms;

		self.Counters.Runs_Invalidated += 1;

		self.Record(Record {
			Run: Active.Run,
			Generation: Active.Generation,
			Plan_Key: Active.Plan_Key.clone(),
			Scope: Record_Scope::Run,
			Stage: Spec.as_ref().map(|Each| Each.Kind.clone()),
			Index: Spec.as_ref().map(|_| Index),
			Name: String::from("run"),
			Op: None,
			Outcome: Kind,
			Detail: Some(Reason.to_string()),
			Duration_Ms: Total_Duration_Ms,
		});

		out.push(Event::Run_Settled {
			Run: Active.Run,
			Generation: Active.Generation,
			Outcome,
			Duration_Ms: Total_Duration_Ms,
			Message: Some(Reason.to_string()),
		});

		let Error = Run_Error {
			Kind: Error_Kind_Value,

			Stage: Spec.as_ref().map(|Each| Each.Kind.clone()),

			Message: Reason.to_string(),
		};

		for Waiter in Active.Waiters.drain(..) {
			let _ = Waiter.send(Err(Error.clone()));
		}

		self.Last = Some(View);

		if let (Some(Operations), Some(Op)) = (self.Operations.clone(), Op) {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _ = Operations.cancel(Op).await;
				},
			);
		}

		true
	}

	/// Cancel one live stage operation by its generational key and flip the
	/// run's cooperative token when the key belongs to the active run.
	fn Cancel(&mut self, Op: RequestKey, Reply: oneshot::Sender<bool>) {
		if let Some(Active) = self.Active.as_ref() {
			if Active.Current_Op == Some(Op) {
				Active.Token.Cancel();
			}
		}

		let Some(Operations) = self.Operations.clone() else {
			let _ = Reply.send(false);

			return;
		};

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let Won = Operations.cancel(Op).await;

					let _ = Reply.send(Won);
				},
			);
		} else {
			let _ = Reply.send(false);
		}
	}

	/// Cancel every live stage operation and flip the active run's token.
	fn Cancel_All(&mut self, Reply: oneshot::Sender<usize>) {
		if let Some(Active) = self.Active.as_ref() {
			Active.Token.Cancel();
		}

		let Some(Operations) = self.Operations.clone() else {
			let _ = Reply.send(0);

			return;
		};

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let Count = Operations.cancel_all().await;

					let _ = Reply.send(Count);
				},
			);
		} else {
			let _ = Reply.send(0);
		}
	}
}

impl ReactorTrait for Owner {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Run { Plan, Key, Mode, Reply } => {
				self.Run(Plan, Key, Mode, Reply, out);
			},

			Command::Cancel { Op, Reply } => {
				self.Cancel(Op, Reply);
			},

			Command::Cancel_All { Reply } => {
				self.Cancel_All(Reply);
			},

			Command::Invalidate { Reply } => {
				self.Generation += 1;

				let Generation = self.Generation;

				let Superseded = self.Supersede(
					"build run superseded by invalidation",
					Record_Kind::Invalidated,
					Run_Outcome::Invalidated,
					Error_Kind::Invalidated,
					out,
				);

				out.push(Event::Invalidated { Generation, Superseded });

				self.Publish();

				let _ = Reply.send(Generation);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				self.On_Completed(Op, Outcome, out);
			},

			Command::Shutdown => {
				if self.Closed {
					return;
				}

				self.Closed = true;

				self.Generation += 1;

				let Cancelled = self.Supersede(
					"build coordinator is shutting down",
					Record_Kind::Invalidated,
					Run_Outcome::Invalidated,
					Error_Kind::Invalidated,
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

/// Cheap cloneable handle to one running build-stage coordinator session.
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
	pub fn Snapshot(&self) -> Snapshot {
		let View = self.Inner.View.borrow();

		(**View).clone()
	}

	/// Observe every newly published snapshot (progress, counters, ledger).
	///
	/// `Latest` coalesces intermediate values for a slow receiver; use the
	/// `Sink` passed to `Start` for every transition event.
	pub fn Subscribe(&self) -> tokio::sync::watch::Receiver<Arc<Snapshot>> {
		self.Inner.View.subscribe()
	}

	/// Whether the session command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }

	/// Run one plan in `Run_Mode::Build` through the session.
	///
	/// # Errors
	///
	/// Returns `Run_Error` for a stage failure, cancellation, deadline,
	/// invalidation, busy/closed rejection or a closed channel.
	pub async fn Run(&self, Plan: &Plan) -> Result<Report, Run_Error> {
		self.Run_In_Mode(Run_Mode::Build, Plan).await
	}

	/// Run one read-only check plan through the session.
	///
	/// # Errors
	///
	/// Returns `Run_Error::Not_Read_Only` before admission when the plan names
	/// a writing stage, plus every refusal `Run` can return.
	pub async fn Run_Checked(&self, Plan: &Plan) -> Result<Report, Run_Error> {
		self.Run_In_Mode(Run_Mode::Check, Plan).await
	}

	/// Run one plan in an explicit mode through the session.
	///
	/// # Errors
	///
	/// Returns the typed `Run_Error` for every non-completed settlement or
	/// admission refusal.
	pub async fn Run_In_Mode(
		&self,

		Mode: Run_Mode,

		Plan: &Plan,
	) -> Result<Report, Run_Error> {
		let Key = Plan.Key();

		let Plan = Arc::new(Plan.clone());

		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Run { Plan, Key, Mode, Reply })
			.await
			.map_err(|_| Run_Error::Closed())?;

		Response.await.map_err(|_| Run_Error::Dropped())?
	}

	/// Cancel one live stage operation by its generational key.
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
			.map_err(|_| String::from("build coordinator is closed"))?;

		Response
			.await
			.map_err(|_| String::from("build coordinator dropped the request"))
	}

	/// Cancel every live stage operation.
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
			.map_err(|_| String::from("build coordinator is closed"))?;

		Response
			.await
			.map_err(|_| String::from("build coordinator dropped the request"))
	}

	/// Supersede the live run and return the new session generation.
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
			.map_err(|_| String::from("build coordinator is closed"))?;

		Response
			.await
			.map_err(|_| String::from("build coordinator dropped the request"))
	}
}

/// Environment switch for the opt-in build-stage coordinator.
pub const Gate_Env: &str = "LAND_REACTOR_BUILD_STAGES";

/// Whether the opt-in build-stage coordinator is requested
/// (`LAND_REACTOR_BUILD_STAGES` truthy: `1`, `true`, `on`, `yes` or `enabled`).
/// Off by default, so the synchronous build pipeline stays the default path.
pub fn Requested() -> bool {
	Hosted::Environment::Read::String(Gate_Env)
		.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}

/// Spawn one build-stage coordinator session over a caller-supplied runner.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start(
	Options: Options,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Start_With_Clock(
		Options,
		Arc::new(Hosted::Time::System_Clock::New()),
		Runner,
		Sink,
	)
}

/// Spawn one build-stage coordinator session over an injected clock.
pub fn Start_With_Clock(
	Options: Options,

	Clock: Arc<dyn Hosted::Time::Clock>,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Launch(Options, Clock, Runner, Sink)
}

fn Launch(
	Options: Options,

	Clock: Arc<dyn Hosted::Time::Clock>,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,
		Active: None,
		Last: None,
		Closed: false,
		Counters: Counters::default(),
		Ledger: Vec::new(),
		Ledger_Dropped: 0,
		Runtime: None,
	}));

	let Slot: Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) =
		spawn_operations::<String, String, Forward, _>(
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
			Clock,
			Runner,
			Operations: Some(Operations),
			Forward_Task: Some(Forward_Task),
			Actor_Slot: Arc::clone(&Slot),
			View: View.clone(),
			Active: None,
			Last: None,
			Next_Run: 0,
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

/// Run the real export hook plan through a fresh coordinator session, folding
/// every hook through `Store::Workflow::Procedure::Advance` exactly like
/// `Build::Driver::Procedure::Run`.
///
/// Returns `None` when already inside a Tokio runtime or when the
/// current-thread runtime cannot be built, so the caller falls back to the
/// synchronous fold.
pub fn Run_Export(
	Plan: &[Store::Workflow::Step::Type],

	Context:&crate::Build::Driver::Export::Contract::Context::ContractContextRowType,
) -> Option<(Vec<Store::Workflow::Step::Type>, Result<(), String>)> {
	if Hosted::Execution::Runtime::Available() {
		return None;
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return None,
	};

	// Stage_Spec.Name is the procedure step id; Stage_Kind maps the step's
	// export hook through From_Hook (hook names owned by
	// Export_Handlers::Const).
	let Specs: Vec<Stage_Spec> = Plan
		.iter()
		.map(|Step| {
			let Hook = Step.ID.rsplit('/').next().unwrap_or("");

			let Kind = Stage_Kind::From_Hook(Hook)
				.unwrap_or_else(|| Stage_Kind::Named(Hook.to_string()));

			Stage_Spec::New(Kind, Step.ID.clone())
		})
		.collect();

	let Coordinated_Plan = Plan::New(Specs);

	let Shared_Context = Arc::new(Context.clone());

	let Results: Arc<Mutex<Vec<Option<Result<Procedure_Outcome, String>>>>> =
		Arc::new(Mutex::new((0..Plan.len()).map(|_| None).collect::<Vec<_>>()));

	let Runner_Results = Arc::clone(&Results);

	let Runner_Context = Arc::clone(&Shared_Context);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		let Hook =
			Invocation.Stage.Name.rsplit('/').next().unwrap_or("").to_string();

		// Resolve the hook against the existing export handler table; an
		// unknown hook is the same refusal `Procedure::Run` returns.
		let Answer: Result<Procedure_Outcome, String> =
			match crate::Build::Driver::Export::Pipeline::Handler_For::Fn(&Hook)
			{
				Some(Handler) => Handler(&Runner_Context),

				None => Err(format!("unknown export hook: {Hook}")),
			};

		let Detail = match &Answer {
			Ok(One) => Ok(One.Command.clone()),

			Err(Cause) => Err(Cause.clone()),
		};

		// Store the hook outcome by stage index. `Advance` runs in the caller
		// after the session settles, so a late worker can never mutate the
		// folded `Steps` the caller reads.
		if let Some(Slot) = Runner_Results
			.lock()
			.unwrap_or_else(|Each| Each.into_inner())
			.get_mut(Invocation.Index)
		{
			*Slot = Some(Answer);
		}

		Detail
	});

	let (Outcome, Last) =
		Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async move {
			let Handle = Start(Options::default(), Runner, |_| {});

			let Outcome = Handle.Run(&Coordinated_Plan).await;

			let Last = Handle.Snapshot().Last;

			(Outcome, Last)
		});

	// Fold only the stages the session reports as settled (`Completed` or
	// `Failed`); a timed-out, cancelled or invalidated stage is never read
	// from the shared slot, so its still-running worker cannot affect the
	// returned steps.
	let mut Steps = Plan.to_vec();

	let mut Results = Results.lock().unwrap_or_else(|Each| Each.into_inner());

	let Stages = Last.map(|View| View.Stages).unwrap_or_default();

	let mut Failure: Option<String> = None;

	for Index in 0..Plan.len() {
		let Hook = Plan[Index].ID.rsplit('/').next().unwrap_or("").to_string();

		let State = Stages.get(Index).map(|Each| Each.State);

		match State {
			Some(Stage_State::Completed) => {
				match Results[Index].take() {
					Some(Ok(One)) => {
						match Store::Workflow::Procedure::Advance::Fn(
							Steps.as_slice(),
							&Hook,
							"Ran",
							&One.Digest,
							&One.Command,
							&One.Gate,
							&One.Receipt,
						) {
							Ok(Next) => Steps = Next,

							Err(Cause) => {
								Failure = Some(Cause);

								break;
							},
						}
					},

					Some(Err(Cause)) => {
						match Store::Workflow::Procedure::Advance::Fn(
							Steps.as_slice(),
							&Hook,
							"Refused",
							"",
							"",
							"",
							"",
						) {
							Ok(Next) => Steps = Next,

							Err(Advance_Cause) => {
								Failure = Some(Advance_Cause);

								break;
							},
						}

						Failure = Some(Cause);

						break;
					},

					None => {
						Failure = Some(format!(
							"build stage `{}` completed without a recorded hook outcome",
							Plan[Index].ID
						));

						break;
					},
				}
			},

			Some(Stage_State::Failed) => {
				let Recorded = Results[Index].take();

				if let Some(Err(Cause)) = Recorded {
					match Store::Workflow::Procedure::Advance::Fn(
						Steps.as_slice(),
						&Hook,
						"Refused",
						"",
						"",
						"",
						"",
					) {
						Ok(Next) => Steps = Next,

						Err(Advance_Cause) => {
							Failure = Some(Advance_Cause);

							break;
						},
					}

					Failure = Some(Cause);

					break;
				}

				Failure = Some(
					Outcome
						.as_ref()
						.err()
						.map(|Why| Why.Message.clone())
						.unwrap_or_else(|| {
							format!("build stage `{}` failed", Plan[Index].ID)
						}),
				);

				break;
			},

			_ => {
				Failure = Some(
					Outcome
						.as_ref()
						.err()
						.map(|Why| Why.Message.clone())
						.unwrap_or_else(|| {
							String::from("export run did not complete")
						}),
				);

				break;
			},
		}
	}

	drop(Results);

	let Result = match Failure {
		Some(Cause) => Err(Cause),

		None => {
			match Outcome {
				Ok(_) => Ok(()),

				Err(Why) => Err(Why.Message),
			}
		},
	};

	Some((Steps, Result))
}

/// Run the real legacy profile sequence `Prepare -> Execute -> Size ->
/// Package` through a fresh coordinator session. The package stage is a no-op
/// unless `Request.Requested` is true.
///
/// Returns `None` when already inside a Tokio runtime or when the
/// current-thread runtime cannot be built, so the caller falls back to the
/// synchronous sequence. The original typed `Generator::Runtime::Error::Enum`
/// of a failing `Prepare`/`Execute` is preserved; coordinator-generated
/// refusals surface as `Enum::Refused`.
pub fn Run_Legacy(
	Root: &std::path::Path,

	Plan_Value: &crate::Build::Resolution::Plan::ResolutionPlanRow,

	Profile: &str,

	Config: &crate::Configuration::MaintainConfigurationRow,

	Environment: &BBTreeMap<String, String>,

	BuildArgs: &[String],

	Request: &crate::Build::Package::Stage::Request,
) -> Option<::Generator::Runtime::Error::Result::ErrorResultType<()>> {
	if Hosted::Execution::Runtime::Available() {
		return None;
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return None,
	};

	// The legacy stage order is derived by the one build-ordering owner
	// (`Build::Order::Stages(Pipeline::Legacy)`) from declared stage
	// inputs/outputs; this adapter maps each ordered stage id once through
	// `Stage_Kind::From_Legacy_Stage` and never keeps a second stage list.
	let Stages = match crate::Build::Order::Stages(
		crate::Build::Order::Pipeline::Legacy,
		None,
	) {
		Ok(Stages) => Stages,

		Err(Why) => {
			return Some(Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!("build order: {Why}"),
				),
			));
		},
	};

	let Coordinated_Plan = Plan::New(
		Stages
			.iter()
			.map(|Each| {
				let Kind = Stage_Kind::From_Legacy_Stage(&Each.ID)
					.unwrap_or_else(|| Stage_Kind::Named(Each.ID.clone()));

				Stage_Spec::New(Kind, Each.ID.clone())
			})
			.collect(),
	);

	let Profile = Profile.to_string();

	let Config = Config.clone();

	let Environment = Environment.clone();

	let BuildArgs = BuildArgs.to_vec();

	let Root = Root.to_path_buf();

	let Plan_Value = Plan_Value.clone();

	let Request = Request.clone();

	let Slot: Arc<
		Mutex<Option<::Generator::Runtime::Error::RuntimeErrorEnum>>,
	> = Arc::new(Mutex::new(None));

	let Slot_For_Runner = Arc::clone(&Slot);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		match &Invocation.Stage.Kind {
			Stage_Kind::Prepare => {
				match crate::Build::Driver::CLI::Stage::Prepare::Fn(
					&Environment,
				) {
					Ok(()) => Ok(String::from("Rest/Tree ready")),

					Err(Cause) => {
						let Text = Cause.to_string();

						*Slot_For_Runner
							.lock()
							.unwrap_or_else(|Each| Each.into_inner()) =
							Some(Cause);

						Err(Text)
					},
				}
			},

			Stage_Kind::Execute => {
				match crate::Build::Driver::CLI::Stage::Execute::Fn(
					&Profile,
					&Config,
					&Environment,
					&BuildArgs,
				) {
					Ok(()) => Ok(String::from("build command finished")),

					Err(Cause) => {
						let Text = Cause.to_string();

						*Slot_For_Runner
							.lock()
							.unwrap_or_else(|Each| Each.into_inner()) =
							Some(Cause);

						Err(Text)
					},
				}
			},

			Stage_Kind::Size => {
				crate::Build::Driver::CLI::Size::Size::Fn(
					&Profile,
					&Environment,
				);

				Ok(String::from("sizes reported"))
			},

			Stage_Kind::Package => {
				if !Request.Requested {
					Ok(String::from("package not requested"))
				} else {
					match crate::Build::Package::Stage::Stage_Package(
						&Root,
						&Plan_Value,
						&Environment,
						&Request,
					) {
						Ok(Outcome) => {
							Ok(format!(
								"portable package verified: {}",
								Outcome.Manifest_SHA256
							))
						},

						Err(Cause) => Err(Cause),
					}
				}
			},

			Other => {
				Err(format!(
					"build coordinator legacy plan received unexpected stage `{}`",
					Other.As_Str()
				))
			},
		}
	});

	let Outcome =
		Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async move {
			let Handle = Start(Options::default(), Runner, |_| {});

			Handle.Run(&Coordinated_Plan).await
		});

	match Outcome {
		Ok(_) => Some(Ok(())),

		Err(Why) => {
			let Stored =
				Slot.lock().unwrap_or_else(|Each| Each.into_inner()).take();

			Some(Err(Stored.unwrap_or_else(|| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					Why.Message,
				)
			})))
		},
	}
}

#[cfg(test)]
mod Tests {
	use std::sync::{Condvar, Mutex as Std_Mutex};

	use super::*;

	fn Plan_Of(Stages: &[(Stage_Kind, &str)]) -> Plan {
		Plan::New(
			Stages
				.iter()
				.map(|(Kind, Name)| Stage_Spec::New(Kind.clone(), *Name))
				.collect(),
		)
	}

	/// Deterministic release gate for a blocking fake stage; no sleeps.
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
	async fn Runs_Stages_In_Order_And_Publishes_Progress() {
		let Gate = Gate::New();

		let Held = Arc::clone(&Gate);

		let Seen: Arc<Std_Mutex<Vec<String>>> =
			Arc::new(Std_Mutex::new(Vec::new()));

		let Seen_Runner = Arc::clone(&Seen);

		let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
			Seen_Runner.lock().unwrap_or_else(|Each| Each.into_inner()).push(
				format!("{}:{}", Invocation.Index, Invocation.Stage.Name),
			);

			if Invocation.Stage.Kind == Stage_Kind::Compile {
				Held.Wait();
			}

			Ok(format!("done {}", Invocation.Stage.Name))
		});

		let Events: Arc<Std_Mutex<Vec<Event>>> =
			Arc::new(Std_Mutex::new(Vec::new()));

		let Sink_Events = Arc::clone(&Events);

		let Handle = Start(Options::default(), Runner, move |Each| {
			Sink_Events
				.lock()
				.unwrap_or_else(|Each| Each.into_inner())
				.push(Each);
		});

		let Plan = Plan_Of(&[
			(Stage_Kind::Resolve, "resolve"),
			(Stage_Kind::Compile, "compile"),
			(Stage_Kind::Package, "package"),
		]);

		let Waiter_Handle = Handle.clone();

		let Waiter_Plan = Plan.clone();

		let Waiter =
			tokio::spawn(async move { Waiter_Handle.Run(&Waiter_Plan).await });

		for _ in 0..2000 {
			let Ready = Handle.Snapshot().Active.as_ref().is_some_and(|Run| {
				Run.Current == Some(1)
					&& Run.Stages[1].State == Stage_State::Running
			});

			if Ready {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		let Active = View.Active.expect("a run must be active");

		assert_eq!(Active.Stages.len(), 3);

		assert_eq!(Active.Stages[0].State, Stage_State::Completed);

		assert_eq!(Active.Stages[0].Detail.as_deref(), Some("done resolve"));

		assert!(Active.Stages[0].Op.is_some());

		assert_eq!(Active.Stages[1].State, Stage_State::Running);

		assert_eq!(Active.Stages[2].State, Stage_State::Pending);

		assert_eq!(Active.Current, Some(1));

		assert_eq!(View.Counters.Stages_Started, 2);

		assert_eq!(View.Counters.Stages_Completed, 1);

		Gate.Release();

		let Report = Waiter.await.expect("join").expect("run must complete");

		assert_eq!(Report.Outcome, Run_Outcome::Completed);

		assert_eq!(Report.Stages.len(), 3);

		assert!(
			Report
				.Stages
				.iter()
				.all(|Each| Each.State == Stage_State::Completed)
		);

		assert_eq!(
			*Seen.lock().unwrap_or_else(|Each| Each.into_inner()),
			vec![
				String::from("0:resolve"),
				String::from("1:compile"),
				String::from("2:package"),
			]
		);

		let View = Handle.Snapshot();

		assert!(View.Active.is_none());

		let Last = View.Last.expect("last run view");

		assert_eq!(Last.Outcome, Run_Outcome::Completed);

		assert_eq!(Last.Run, Report.Run);

		assert_eq!(View.Counters.Runs_Submitted, 1);

		assert_eq!(View.Counters.Runs_Completed, 1);

		assert_eq!(View.Counters.Runs_Failed, 0);

		assert_eq!(View.Counters.Stages_Started, 3);

		assert_eq!(View.Counters.Stages_Completed, 3);

		let Ledger = &View.Ledger;

		assert_eq!(
			Ledger
				.iter()
				.filter(|Each| {
					Each.Scope == Record_Scope::Stage
						&& Each.Outcome == Record_Kind::Completed
				})
				.count(),
			3
		);

		assert!(Ledger.iter().any(|Each| {
			Each.Scope == Record_Scope::Run
				&& Each.Outcome == Record_Kind::Completed
		}));

		let Kinds: Vec<&'static str> = Events
			.lock()
			.unwrap_or_else(|Each| Each.into_inner())
			.iter()
			.map(|Each| {
				match Each {
					Event::Run_Started { .. } => "run-started",

					Event::Stage_Started { .. } => "stage-started",

					Event::Stage_Settled { .. } => "stage-settled",

					Event::Run_Settled { .. } => "run-settled",

					Event::Coalesced { .. } => "coalesced",

					Event::Rejected { .. } => "rejected",

					Event::Stale { .. } => "stale",

					Event::Invalidated { .. } => "invalidated",

					Event::Shutdown { .. } => "shutdown",
				}
			})
			.collect();

		assert_eq!(
			Kinds,
			vec![
				"run-started",
				"stage-started",
				"stage-settled",
				"stage-started",
				"stage-settled",
				"stage-started",
				"stage-settled",
				"run-settled",
			]
		);
	}

	#[tokio::test]
	async fn Stage_Failure_Stops_Later_Stages_And_Preserves_Message() {
		let Calls: Arc<Std_Mutex<Vec<String>>> =
			Arc::new(Std_Mutex::new(Vec::new()));

		let Calls_Runner = Arc::clone(&Calls);

		let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
			Calls_Runner
				.lock()
				.unwrap_or_else(|Each| Each.into_inner())
				.push(Invocation.Stage.Name.clone());

			match Invocation.Stage.Kind {
				Stage_Kind::Derive => Err(String::from("derive exploded")),

				_ => Ok(String::from("ok")),
			}
		});

		let Handle = Start(Options::default(), Runner, |_| {});

		let Plan = Plan_Of(&[
			(Stage_Kind::Resolve, "resolve"),
			(Stage_Kind::Derive, "derive"),
			(Stage_Kind::Build, "build"),
		]);

		let Error = Handle
			.Run(&Plan)
			.await
			.expect_err("a derive failure must fail the run");

		assert_eq!(Error.Kind, Error_Kind::Failed);

		assert_eq!(Error.Stage, Some(Stage_Kind::Derive));

		assert_eq!(Error.Message, "derive exploded");

		assert_eq!(
			*Calls.lock().unwrap_or_else(|Each| Each.into_inner()),
			vec![String::from("resolve"), String::from("derive")]
		);

		let View = Handle.Snapshot();

		let Last = View.Last.expect("last run view");

		assert_eq!(Last.Outcome, Run_Outcome::Failed);

		assert_eq!(
			Last.Stages
				.iter()
				.map(|Each| Each.State)
				.collect::<Vec<Stage_State>>(),
			vec![
				Stage_State::Completed,
				Stage_State::Failed,
				Stage_State::Skipped,
			]
		);

		assert_eq!(Last.Stages[1].Detail.as_deref(), Some("derive exploded"));

		assert_eq!(View.Counters.Runs_Failed, 1);

		assert_eq!(View.Counters.Runs_Completed, 0);

		assert_eq!(View.Counters.Stages_Completed, 1);

		assert_eq!(View.Counters.Stages_Failed, 1);

		assert_eq!(View.Counters.Stages_Skipped, 1);

		assert!(View.Ledger.iter().any(|Each| {
			Each.Scope == Record_Scope::Stage
				&& Each.Outcome == Record_Kind::Failed
				&& Each.Detail.as_deref() == Some("derive exploded")
		}));

		assert!(View.Ledger.iter().any(|Each| {
			Each.Scope == Record_Scope::Run
				&& Each.Outcome == Record_Kind::Failed
				&& Each.Stage == Some(Stage_Kind::Derive)
		}));

		// A failed run releases the session for the next plan.
		let Next = Handle
			.Run(&Plan_Of(&[(Stage_Kind::Resolve, "resolve")]))
			.await
			.expect("a new run is admitted after settlement");

		assert_eq!(Next.Outcome, Run_Outcome::Completed);
	}

	#[tokio::test]
	async fn Cancel_Settles_Running_Stage_And_Late_Result_Is_Not_Applied() {
		let Gate = Gate::New();

		let Held = Arc::clone(&Gate);

		let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
			Held.Wait();

			Ok(format!("finished {}", Invocation.Stage.Name))
		});

		let Handle = Start(Options::default(), Runner, |_| {});

		let Plan = Plan_Of(&[
			(Stage_Kind::Prepare, "prepare"),
			(Stage_Kind::Execute, "execute"),
		]);

		let Waiter_Handle = Handle.clone();

		let Waiter_Plan = Plan.clone();

		let Waiter =
			tokio::spawn(async move { Waiter_Handle.Run(&Waiter_Plan).await });

		let mut Op: Option<RequestKey> = None;

		for _ in 0..2000 {
			let View = Handle.Snapshot();

			if let Some(Active) = View.Active.as_ref() {
				if Active.Stages[0].State == Stage_State::Running {
					Op = Active.Stages[0].Op;

					break;
				}
			}

			tokio::task::yield_now().await;
		}

		let Op = Op.expect("a running stage must expose its operation key");

		assert!(Handle.Cancel(Op).await.expect("cancel reply"));

		Gate.Release();

		let Error = Waiter
			.await
			.expect("join")
			.expect_err("a cancelled run must refuse");

		assert_eq!(Error.Kind, Error_Kind::Cancelled);

		assert_eq!(Error.Stage, Some(Stage_Kind::Prepare));

		assert!(Error.Message.contains("cancelled"), "{}", Error.Message);

		for _ in 0..2000 {
			let View = Handle.Snapshot();

			if View.Counters.Runs_Cancelled == 1 && View.Active.is_none() {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Runs_Cancelled, 1);

		assert_eq!(View.Counters.Stages_Cancelled, 1);

		assert_eq!(View.Counters.Stages_Skipped, 1);

		assert_eq!(View.Counters.Stages_Completed, 0);

		assert_eq!(View.Counters.Runs_Completed, 0);

		let Last = View.Last.expect("last run view");

		assert_eq!(Last.Outcome, Run_Outcome::Cancelled);

		assert_eq!(Last.Stages[0].State, Stage_State::Cancelled);

		assert_eq!(Last.Stages[1].State, Stage_State::Skipped);

		// Cancelling a stale key never wins.
		assert!(!Handle.Cancel(Op).await.expect("stale cancel reply"));
	}

	#[tokio::test]
	async fn Invalidate_Bumps_Generation_And_Late_Completion_Is_Stale() {
		let Runner: Runner = Arc::new(|Invocation: &Invocation| {
			Ok(format!("done {}", Invocation.Stage.Name))
		});

		let Handle = Start(Options::default(), Runner, |_| {});

		let Plan = Arc::new(Plan_Of(&[
			(Stage_Kind::Resolve, "resolve"),
			(Stage_Kind::Build, "build"),
		]));

		let Key = Plan.Key();

		let (Run_Tx, Run_Rx) = oneshot::channel();

		let (Invalidate_Tx, Invalidate_Rx) = oneshot::channel();

		// Both commands are queued before the actor runs, so the actor drains
		// them in one batch: the first admits the run, the second supersedes it
		// before the blocking task can settle.
		Handle
			.Inner
			.Actor
			.try_send(Command::Run {
				Plan: Arc::clone(&Plan),
				Key,
				Mode: Run_Mode::Build,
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
			.expect_err("invalidate must supersede the in-flight run");

		assert_eq!(Refused.Kind, Error_Kind::Invalidated);

		assert!(Refused.Message.contains("superseded"), "{}", Refused.Message);

		assert_eq!(Invalidate_Rx.await.expect("invalidate reply"), 1);

		// Let the already-admitted operation settle; its completion must be
		// rejected as stale instead of being applied to the new generation.
		for _ in 0..2000 {
			if Handle.Snapshot().Counters.Stale >= 1 {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		assert_eq!(View.Generation, 1);

		assert_eq!(View.Counters.Runs_Submitted, 1);

		assert_eq!(View.Counters.Runs_Invalidated, 1);

		assert_eq!(View.Counters.Stale, 1);

		assert_eq!(View.Counters.Runs_Completed, 0);

		assert!(View.Active.is_none());

		assert!(
			View.Ledger
				.iter()
				.any(|Each| Each.Outcome == Record_Kind::Invalidated)
		);

		assert!(
			View.Ledger.iter().any(|Each| Each.Outcome == Record_Kind::Stale)
		);

		// The new generation admits a fresh run.
		let Report = Handle
			.Run(&Plan_Of(&[(Stage_Kind::Verify, "verify")]))
			.await
			.expect("a fresh run is admitted after invalidation");

		assert_eq!(Report.Generation, 1);

		assert_eq!(Report.Outcome, Run_Outcome::Completed);
	}

	#[tokio::test]
	async fn Zero_Timeout_Settles_TimedOut() {
		let Runner: Runner =
			Arc::new(|_: &Invocation| Ok(String::from("too late")));

		let Handle = Start(
			Options { Timeout: Duration::ZERO, ..Options::default() },
			Runner,
			|_| {},
		);

		let Plan = Plan_Of(&[
			(Stage_Kind::Verify, "verify"),
			(Stage_Kind::Settle, "settle"),
		]);

		let Error = Handle
			.Run(&Plan)
			.await
			.expect_err("zero timeout must settle TimedOut");

		assert_eq!(Error.Kind, Error_Kind::Timed_Out);

		assert_eq!(Error.Stage, Some(Stage_Kind::Verify));

		assert!(Error.Message.contains("deadline"), "{}", Error.Message);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Runs_Timed_Out, 1);

		assert_eq!(View.Counters.Stages_Timed_Out, 1);

		assert_eq!(View.Counters.Stages_Skipped, 1);

		assert_eq!(View.Counters.Runs_Completed, 0);

		let Last = View.Last.expect("last run view");

		assert_eq!(Last.Stages[0].State, Stage_State::Timed_Out);

		assert_eq!(Last.Stages[1].State, Stage_State::Skipped);

		assert!(View.Ledger.iter().any(|Each| {
			Each.Scope == Record_Scope::Stage
				&& Each.Outcome == Record_Kind::Timed_Out
		}));
	}

	#[tokio::test]
	async fn Stage_Timeout_Override_Beats_Session_Timeout() {
		let Runner: Runner =
			Arc::new(|_: &Invocation| Ok(String::from("too late")));

		let Handle = Start(Options::default(), Runner, |_| {});

		let Plan = Plan::New(vec![
			Stage_Spec::New(Stage_Kind::Verify, "verify")
				.With_Timeout(Duration::ZERO),
		]);

		let Error = Handle
			.Run(&Plan)
			.await
			.expect_err("stage timeout override must apply");

		assert_eq!(Error.Kind, Error_Kind::Timed_Out);

		assert_eq!(Error.Stage, Some(Stage_Kind::Verify));

		assert!(Error.Message.contains("deadline"), "{}", Error.Message);
	}

	#[tokio::test]
	async fn Busy_Rejects_Different_Plan_And_Same_Plan_Coalesces() {
		let Gate = Gate::New();

		let Held = Arc::clone(&Gate);

		let Calls: Arc<Std_Mutex<usize>> = Arc::new(Std_Mutex::new(0));

		let Calls_Runner = Arc::clone(&Calls);

		let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
			*Calls_Runner.lock().unwrap_or_else(|Each| Each.into_inner()) += 1;

			if Invocation.Stage.Kind == Stage_Kind::Build {
				Held.Wait();
			}

			Ok(String::from("ok"))
		});

		let Handle = Start(Options::default(), Runner, |_| {});

		let Plan = Plan_Of(&[
			(Stage_Kind::Resolve, "resolve"),
			(Stage_Kind::Build, "build"),
		]);

		let Other = Plan_Of(&[(Stage_Kind::Resolve, "resolve")]);

		let First_Handle = Handle.clone();

		let First_Plan = Plan.clone();

		let First =
			tokio::spawn(async move { First_Handle.Run(&First_Plan).await });

		for _ in 0..2000 {
			let Ready = Handle
				.Snapshot()
				.Active
				.as_ref()
				.is_some_and(|Run| Run.Current == Some(1));

			if Ready {
				break;
			}

			tokio::task::yield_now().await;
		}

		let Second_Handle = Handle.clone();

		let Second_Plan = Plan.clone();

		let Second =
			tokio::spawn(async move { Second_Handle.Run(&Second_Plan).await });

		for _ in 0..2000 {
			let Joined = Handle
				.Snapshot()
				.Active
				.as_ref()
				.is_some_and(|Run| Run.Waiters == 2);

			if Joined {
				break;
			}

			tokio::task::yield_now().await;
		}

		assert_eq!(Handle.Snapshot().Active.expect("active run").Waiters, 2);

		let Busy = Handle
			.Run(&Other)
			.await
			.expect_err("a different plan must be refused while busy");

		assert_eq!(Busy.Kind, Error_Kind::Busy);

		assert!(Busy.Message.contains("busy"), "{}", Busy.Message);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Rejected, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		Gate.Release();

		let First_Report = First.await.expect("join").expect("first run");

		let Second_Report = Second.await.expect("join").expect("second run");

		assert_eq!(First_Report, Second_Report);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Runs_Submitted, 1);

		assert_eq!(View.Counters.Runs_Completed, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		assert_eq!(View.Counters.Rejected, 1);

		assert_eq!(View.Counters.Stages_Completed, 2);

		assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 2);

		let Next = Handle
			.Run(&Other)
			.await
			.expect("a new plan is admitted after settlement");

		assert_eq!(Next.Outcome, Run_Outcome::Completed);
	}

	#[tokio::test]
	async fn Check_Mode_Refuses_Writing_Stage_And_Enters_Read_Only_Guard() {
		let Calls: Arc<Std_Mutex<usize>> = Arc::new(Std_Mutex::new(0));

		let Calls_Runner = Arc::clone(&Calls);

		let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
			*Calls_Runner.lock().unwrap_or_else(|Each| Each.into_inner()) += 1;

			if Invocation.Mode == Run_Mode::Check
				&& !::Facts::Read_Only::Active()
			{
				return Err(String::from(
					"check stage ran without the read-only facts guard",
				));
			}

			Ok(String::from("checked"))
		});

		let Handle = Start(Options::default(), Runner, |_| {});

		let Writing = Plan_Of(&[
			(Stage_Kind::Resolve, "resolve"),
			(Stage_Kind::Build, "build"),
		]);

		let Refused = Handle
			.Run_Checked(&Writing)
			.await
			.expect_err("Check mode must refuse a writing stage");

		assert_eq!(Refused.Kind, Error_Kind::Not_Read_Only);

		assert_eq!(Refused.Stage, Some(Stage_Kind::Build));

		assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 0);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Rejected, 1);

		assert_eq!(View.Counters.Runs_Submitted, 0);

		assert!(View.Last.is_none());

		let Read_Only_Plan = Plan_Of(&[
			(Stage_Kind::Facts, "facts"),
			(Stage_Kind::Verify, "verify"),
		]);

		let Report = Handle
			.Run_Checked(&Read_Only_Plan)
			.await
			.expect("read-only check plan runs");

		assert_eq!(Report.Outcome, Run_Outcome::Completed);

		assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 2);

		// The guard is thread-local to the blocking worker; the caller's thread
		// is not left read-only.
		assert!(!::Facts::Read_Only::Active());

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Runs_Completed, 1);

		assert_eq!(View.Counters.Stages_Completed, 2);
	}

	#[tokio::test]
	async fn Shutdown_Settles_Active_Run_And_Refuses_New_Runs() {
		let Gate = Gate::New();

		let Held = Arc::clone(&Gate);

		let Runner: Runner = Arc::new(move |_: &Invocation| {
			Held.Wait();

			Ok(String::from("late"))
		});

		let Handle = Start(Options::default(), Runner, |_| {});

		let Plan = Plan_Of(&[(Stage_Kind::Prepare, "prepare")]);

		let Waiter_Handle = Handle.clone();

		let Waiter_Plan = Plan.clone();

		let Waiter =
			tokio::spawn(async move { Waiter_Handle.Run(&Waiter_Plan).await });

		for _ in 0..2000 {
			let Running =
				Handle.Snapshot().Active.as_ref().is_some_and(|Run| {
					Run.Stages[0].State == Stage_State::Running
				});

			if Running {
				break;
			}

			tokio::task::yield_now().await;
		}

		Handle
			.Inner
			.Actor
			.try_send(Command::Shutdown)
			.expect("enqueue shutdown");

		Gate.Release();

		let Error = Waiter
			.await
			.expect("join")
			.expect_err("shutdown must settle the active run");

		assert_eq!(Error.Kind, Error_Kind::Invalidated);

		assert!(Error.Message.contains("shutting down"), "{}", Error.Message);

		for _ in 0..2000 {
			if Handle.Snapshot().Closed {
				break;
			}

			tokio::task::yield_now().await;
		}

		let View = Handle.Snapshot();

		assert!(View.Closed);

		assert!(View.Active.is_none());

		assert_eq!(View.Counters.Runs_Invalidated, 1);

		assert!(View.Ledger.iter().any(|Each| {
			Each.Outcome == Record_Kind::Invalidated
				&& Each.Detail.as_deref()
					== Some("build coordinator is shutting down")
		}));

		let Refused = Handle
			.Run(&Plan)
			.await
			.expect_err("a closed coordinator refuses new runs");

		assert_eq!(Refused.Kind, Error_Kind::Closed);

		assert!(Refused.Message.contains("shut down"), "{}", Refused.Message);
	}

	#[tokio::test]
	async fn Empty_Plan_Completes_Without_A_Stage() {
		let Calls: Arc<Std_Mutex<usize>> = Arc::new(Std_Mutex::new(0));

		let Calls_Runner = Arc::clone(&Calls);

		let Runner: Runner = Arc::new(move |_: &Invocation| {
			*Calls_Runner.lock().unwrap_or_else(|Each| Each.into_inner()) += 1;

			Ok(String::new())
		});

		let Handle = Start(Options::default(), Runner, |_| {});

		let Report = Handle
			.Run(&Plan::New(Vec::new()))
			.await
			.expect("an empty plan completes");

		assert_eq!(Report.Outcome, Run_Outcome::Completed);

		assert!(Report.Stages.is_empty());

		assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 0);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Runs_Submitted, 1);

		assert_eq!(View.Counters.Runs_Completed, 1);

		assert_eq!(View.Counters.Stages_Started, 0);

		assert!(View.Active.is_none());
	}

	#[test]
	fn Stage_Kind_Maps_Export_Hooks_And_Read_Only_Classification() {
		for (Hook, Kind) in [
			("resolve", Stage_Kind::Resolve),
			("derive", Stage_Kind::Derive),
			("compile", Stage_Kind::Compile),
			("stage", Stage_Kind::Stage),
			("build", Stage_Kind::Build),
			("package", Stage_Kind::Package),
			("verify", Stage_Kind::Verify),
			("settle", Stage_Kind::Settle),
		] {
			assert_eq!(Stage_Kind::From_Hook(Hook), Some(Kind));
		}

		assert_eq!(Stage_Kind::From_Hook("retire"), None);

		assert_eq!(Stage_Kind::From_Hook("facts"), None);

		assert_eq!(Stage_Kind::From_Hook("extract-facts"), None);

		for (ID, Kind) in [
			("prepare", Stage_Kind::Prepare),
			("execute", Stage_Kind::Execute),
			("size", Stage_Kind::Size),
			("package", Stage_Kind::Package),
		] {
			assert_eq!(Stage_Kind::From_Legacy_Stage(ID), Some(Kind.clone()));

			assert_eq!(Kind.As_Str(), ID);
		}

		assert_eq!(Stage_Kind::From_Legacy_Stage("resolve"), None);

		assert_eq!(Stage_Kind::From_Legacy_Stage("facts"), None);

		assert_eq!(Stage_Kind::From_Legacy_Stage("extract-facts"), None);

		assert!(Stage_Kind::Resolve.Is_Read_Only());

		assert!(Stage_Kind::Facts.Is_Read_Only());

		assert!(Stage_Kind::Derive.Is_Read_Only());

		assert!(Stage_Kind::Verify.Is_Read_Only());

		assert!(Stage_Kind::Size.Is_Read_Only());

		assert!(!Stage_Kind::Prepare.Is_Read_Only());

		assert!(!Stage_Kind::Execute.Is_Read_Only());

		assert!(!Stage_Kind::Build.Is_Read_Only());

		assert!(!Stage_Kind::Package.Is_Read_Only());

		assert!(!Stage_Kind::Settle.Is_Read_Only());

		assert!(!Stage_Kind::Named(String::from("custom")).Is_Read_Only());

		let Plan = Plan_Of(&[
			(Stage_Kind::Resolve, "resolve"),
			(Stage_Kind::Build, "build"),
		]);

		assert_eq!(
			Plan.First_Writing_Stage().map(|Each| &Each.Kind),
			Some(&Stage_Kind::Build)
		);

		assert_ne!(
			Plan.Key(),
			Plan_Of(&[(Stage_Kind::Resolve, "resolve")]).Key()
		);
	}
}

use Hosted::Time::Clock as _;

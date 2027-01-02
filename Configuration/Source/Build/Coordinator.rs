//! # Build::Coordinator: opt-in single-owner build-stage coordinator
//!
//! ## Contract
//!
//! - `Entry::Start::Fn(Options, Runner, Sink)` spawns one `Reactor` session that owns the
//!   active build run: its ordered stage plan, per-stage states, session
//!   generation, cancellation token, counters, bounded outcome ledger and
//!   `Latest<Arc<View::Snapshot::Struct>>`. `Plan::Runner::Type` is the caller-supplied stage body
//!   `Fn(&Plan::Invocation::Struct) -> Result<String, String>`; the coordinator never
//!   implements a build step itself.
//! - `Entry::Start_With_Clock::Fn(Options, Clock, Runner, Sink)` is the same session over
//!   an injected `Hosted::Time::Clock::Clock`; every run and stage duration is a
//!   monotonic uptime delta on that clock (tests pass a `Manual_Clock`).
//! - Typed commands (`Protocol::Command::Enum`): `Run { Plan, Key, Mode, Reply }` admits one
//!   ordered plan, `Cancel { Op, Reply }` cancels the live stage operation,
//!   `Cancel_All`, `Invalidate` supersedes the live run under a new generation,
//!   `Completed(Completion<String, String>)` routes an `Operations` settlement
//!   back to the owner, and `Shutdown` is the graceful stop sent by the last
//!   external `Handle::Struct`.
//! - Typed events (`Protocol::Event::Enum`): `Run_Started`, `Stage_Started`, `Stage_Settled`,
//!   `Run_Settled`, `Coalesced`, `Rejected`, `Stale`, `Invalidated` and
//!   `Shutdown` are emitted through the actor outbox in transition order.
//! - Ordered, completion-driven execution: a run starts its first stage only;
//!   when `Operations` settles that stage (`Protocol::Command::Enum::Completed`), the owner
//!   records the settlement and starts the next stage. Stage bodies run on
//!   `Hosted::Execution::Spawn::Blocking` (`Lane::Background`), never on the
//!   actor task. A stage failure stops the run, preserves the stage's error
//!   message verbatim and marks every later stage `Skipped`.
//! - Every admitted stage is a `Reactor::Operation::Operations` entry with a
//!   generational `RequestKey` and a total deadline (`Plan::Stage_Spec::Struct::Timeout`,
//!   falling back to `View::Options::Struct::Timeout`). `View::Options::Struct::Max_In_Flight` bounds the
//!   permit pool; `View::Options::Struct::Capacity` bounds the command mailbox and
//!   `View::Options::Struct::Completion_Capacity` the completion mailbox.
//! - Single-flight and admission: one run is active at a time. A `Run` whose
//!   plan key matches the live run in the same generation coalesces onto it
//!   (shared report); a different plan is refused as `Busy` and recorded as
//!   `Rejected`. After settlement a new run is admitted. Rejections never start
//!   a stage.
//! - Cancellation/timeout: `Cancel`, `Cancel_All`, `Invalidate`, `Shutdown` and
//!   a zero/expired deadline settle the live operation through `Operations`
//!   (`Cancelled` / `TimedOut`). The owner also flips the run's `Plan::Cancel_Token::Struct`
//!   so a cooperative stage body can observe cancellation. A synchronous stage
//!   body cannot be preempted: cancellation stops waiting, rejects the late
//!   result and settles the run exactly once.
//! - Stale rejection: `Invalidate` and `Shutdown` increment the session
//!   generation and drain the active run. A completion whose `RequestKey` is no
//!   longer the live stage's key, or whose run generation differs from the
//!   session generation, is recorded `Stale` and never applied.
//! - Read-only check mode: `Vocabulary::Run_Mode::Enum::Check` refuses a plan containing any
//!   writing stage (`Vocabulary::Stage_Kind::Enum::Is_Read_Only`) before admitting it, and enters
//!   `Facts::Read_Only` on the blocking worker thread around the stage body, so
//!   a check-mode stage that reaches `Facts::Ensure::Auto`,
//!   `Derivation::Session` or `Validate::Proactor` verifies facts read-only and
//!   never triggers `Rest Fact`. `Vocabulary::Run_Mode::Enum::Build` is the default and enters no
//!   guard.
//! - Observation: `Handle::Struct::Snapshot` returns the newest immutable `View::Snapshot::Struct`
//!   (`Generation`, `Active`, `Last`, `Closed`, `View::Counters::Struct`, `Ledger`,
//!   `Ledger_Dropped`, `Runtime`); `Handle::Struct::Subscribe` returns the `Latest`
//!   watch receiver. `Latest` coalesces intermediate snapshots; `Sink` receives
//!   every transition event.
//! - Outcomes are a closed vocabulary: `Vocabulary::Record_Kind::Enum` (`Completed`, `Failed`,
//!   `Cancelled`, `Timed_Out`, `Invalidated`, `Stale`, `Skipped`) with
//!   `Vocabulary::Record_Scope::Enum` (`Stage`, `Run`, `Control`), bounded by `View::Options::Struct::Ledger`
//!   through `Reactor::Ring` with evictions in `Ledger_Dropped`. `View::Counters::Struct`
//!   cover submitted/completed/failed/cancelled/timed-out/invalidated runs,
//!   started/completed/failed/cancelled/timed-out/invalidated/skipped stages,
//!   coalesced, rejected and stale settlements.
//! - Opt-in: this module exists only behind the `Reactor` Cargo feature, and
//!   `Entry::Requested::Fn` gates the consumers on `LAND_REACTOR_BUILD_STAGES` (truthy
//!   `1`/`true`/`on`/`yes`/`enabled`). Off by default, so the synchronous build
//!   pipeline is untouched.
//! - Wiring: `Wiring::Run_Export::Fn` runs the real export hook plan (`resolve`, `derive`,
//!   `compile`, `stage`, `build`, `package`, `verify`, `settle`) through one
//!   session and folds each hook through `Store::Workflow::Procedure::Advance`
//!   exactly like `Build::Driver::Procedure::Run`; `Wiring::Run_Legacy::Fn` runs the real
//!   legacy profile sequence `Prepare -> Execute -> Size -> Package`. Both
//!   return `None` when already inside a Tokio runtime or when the
//!   current-thread runtime cannot be built, so the caller falls back to the
//!   synchronous path.
//! - Distinct-vocabulary contract: `Vocabulary::Stage_Kind::Enum` is the opt-in coordinator's
//!   lifecycle vocabulary, not a second stage table or ordering owner.
//!   `Build::Order` owns producer/build-order ordering and the Export/Legacy
//!   procedure stage sequences; `Build::Pipeline` owns the 10 semantic
//!   build/regenerate/watch stages and their report. `Vocabulary::Stage_Kind::Enum` does not
//!   derive labels or order from either: Export hook kinds map from the eight
//!   hooks owned by `Store::Workflow::Procedure::Export_Handlers::Const` via
//!   `Vocabulary::Stage_Kind::From_Hook::Fn`; Legacy kinds map from `Build::Order::Pipeline::Legacy` stage
//!   ids via `Vocabulary::Stage_Kind::From_Legacy_Stage::Fn` while the order still comes from
//!   `Build::Order::Stages`; `Facts` is a coordinator-only read-only lifecycle
//!   kind and `Named` carries unknown/future steps. Labels (`Vocabulary::Stage_Kind::As_Str::Fn`) are
//!   coordinator ledger, plan-key and report labels: overlap with Order stage
//!   ids and the semantic `facts` label is spelling-only, never shared
//!   identity, and labels are never passed to
//!   `Build::Pipeline::Stage::Enum::From_ID`. Coordinator `Outcome::Report::Struct` / `View::Stage_View::Struct` /
//!   `Outcome::Record::Struct` / `Protocol::Event::Enum` / `View::Snapshot::Struct` are the lifecycle reporting contract;
//!   `Build::Order::Graph` and `Build::Pipeline::Report::Struct` remain the reporting
//!   owners for their DAGs and no JSON/report projection is duplicated here.
//!   `Build::Driver::CLI::Resolve::Build` keeps its single-owner dispatch: sync
//!   legacy stages come from `Build::Order::Stages` and the opt-in path
//!   delegates to `Wiring::Run_Legacy::Fn`; export hooks are owned by
//!   `Export_Handlers::Const` / `Handler_For` for both `Procedure::Run` and
//!   `Wiring::Run_Export::Fn`.
//! - Shutdown: the last external `Handle::Struct` sends `Shutdown`; the owner
//!   supersedes the active run, replies to its waiters, drops `Operations`,
//!   aborts the forwarding proactor and releases its self-handle clone so the
//!   actor task drains and ends. `Drop` uses `try_current()` and never panics.
//!
//! ## Limits
//!
//! - `Entry::Start::Fn` requires a Tokio runtime context (it spawns the actor and the
//!   forwarding proactor), exactly like `Actor::spawn`. `Handle::Struct::Snapshot`,
//!   `Handle::Struct::Subscribe` and `Handle::Struct::is_closed` need no runtime.
//! - `Wiring::Run_Export::Fn` and `Wiring::Run_Legacy::Fn` build a current-thread runtime per call and
//!   are single-flight owners only for callers that share one `Handle::Struct`. A
//!   long-lived consumer should keep one `Handle::Struct` and call `Handle::Struct::Run`.
//! - A cancelled or timed-out synchronous stage body may keep running on its
//!   blocking thread (for example a spawned `cargo` child); the coordinator
//!   discards its result and never applies it, but cannot kill it. The
//!   `Plan::Cancel_Token::Struct` is advisory and only as cooperative as the stage body.
//! - Stage bodies run on blocking worker threads inside the session's Tokio
//!   runtime context through `Hosted::Execution::Spawn::Blocking`. A helper
//!   that tests `Hosted::Execution::Runtime::Available()` to pick a sync
//!   fallback (for example `Facts::Proactor::Ensure_Sync` or
//!   `Validate::Proactor::Run`) therefore takes that documented sync fallback
//!   inside a stage; the work still runs, unchanged, on the worker thread.
//! - The bounded ledger stores outcome summaries, not stage output bodies; the
//!   per-stage detail is the runner's `Ok(String)` or the error message.
//! - `Wiring::Run_Legacy::Fn` preserves the original typed
//!   `Generator::Runtime::Error::Enum` of a failing `Prepare`/`Execute` stage
//!   through a private error slot; only coordinator-generated refusals (cancel,
//!   timeout, invalidation, admission) surface as `Enum::Refused`. `Wiring::Run_Export::Fn`
//!   already returns `String` errors, so its error text is unchanged.
//! - `MountainComposition::Pipeline::Run` (the build-script emitter sequence
//!   with heterogeneous closures over a shared mutable `Directives`) is not
//!   wired here; it remains synchronous with its existing `Trace` timing. A
//!   future slice can express its ordered steps as a `Plan::Struct` of
//!   `Vocabulary::Stage_Kind::Enum::Named` stages with a runner that owns the shared state.
//! - The session admits one build run at a time because a build holds the store
//!   lock and mutates guarded files; parallel stage execution is deliberately
//!   not offered.
//!
//! ## Hierarchy
//!
//! - `Vocabulary`: closed stage, run and outcome vocabulary enums
//!   (`Stage_Kind` with `As_Str`/`From_Hook`/`From_Legacy_Stage`/`Is_Read_Only`,
//!   `Stage_State` with `Is_Terminal`, `Run_Mode`, `Run_Outcome`, `Record_Scope`,
//!   `Record_Kind`, `Reject_Reason` and `Error_Kind`).
//! - `Plan`: `Struct` (with `New`, `Single`, `Key`, `First_Writing_Stage`),
//!   `Stage_Spec`, `Cancel_Token`, `Invocation` and `Runner`.
//! - `View`: `Options` (with `Default`, `Normalized`), `Counters`, `Run_View`,
//!   `Stage_View` and `Snapshot`.
//! - `Outcome`: `Report`, `Record` and `Error` (with `Closed`, `Dropped`,
//!   `ImplDisplay`).
//! - `Protocol`: typed session `Command` and transition `Event` enums.
//! - `Session`: `Run_State` (with `View`), `Actor_Slot`, `Slot_Lock`,
//!   `Mark_Skipped`, `Forward` (with `ImplProactor`) and the single-owner
//!   `Owner` state machine with its `View`, `Command`, `Stage`, `Settlement`,
//!   `Completion` and `ImplReactor` children.
//! - `Handle`: the public cloneable handle (`Struct`) with `Snapshot`,
//!   `Subscribe`, `IsClosed`, `Run`, `Run_Checked`, `Run_In_Mode`, `Cancel`,
//!   `Cancel_All`, `Invalidate` and `Inner` (with `ImplDrop`).
//! - `Entry`: `Start`, `Start_With_Clock`, `Launch`, the `Gate_Env` switch and
//!   `Requested`.
//! - `Wiring`: `Run_Export` and `Run_Legacy`.
//! - `Test`: one leaf per unit test plus `Plan_Of` and `Gate` helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Vocabulary;

pub mod Plan;

pub mod View;

pub mod Outcome;

pub mod Protocol;

pub mod Session;

pub mod Handle;

pub mod Entry;

pub mod Wiring;

#[cfg(test)]
mod Test;

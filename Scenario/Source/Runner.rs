//! # Scenario::Runner: execute one declarative scenario into a report
//!
//! ## Contract
//!
//! - `Context::Struct`: the run inputs shared by every step: the Land root, the
//!   neutral run root (`Target/scenario` unless `run_root` overrides it), the
//!   dry-run flag and the `--Scenario-Argument` overrides.
//! - `Entry::Run::Fn(Land_Root, Scenario, DryRun, Overrides) ->
//!   Result<RunResult::Struct, String>`: resolves `Scenario` as a built-in
//!   identifier or a TOML file path, executes the declared steps in order
//!   through the typed `Action` switch, records every result and finalizes the
//!   report. A step failure never aborts the run; only an unknown or invalid
//!   scenario is an `Err`.
//! - Every step runs with its own `Instant` timer; a returned `Outcome::Struct`
//!   maps to `PASS`/`FAIL`/`SKIP`/`ERROR` and `Expect = "fail"` inverts `PASS`
//!   and `FAIL`; `Expect = "skip"` records `SKIP` without executing the action.
//! - Stateful resources created by steps (REPL/CDP connections, the launched
//!   packaged process, owned processes, named leases, staged extension fixtures
//!   and snapshots, workspace fixtures, Git fixtures) are cleaned up before the
//!   report is finalized, in reverse acquisition order: the owned process is
//!   stopped before its workspace is removed.
//! - `Artifacts`: structured artifacts steps recorded (for example
//!   `parity_report`), returned beside the report so the command can write
//!   them.
//! - Default probe endpoints come from `Common::Generated::Endpoint`:
//!   `WebView2CDP_DefaultPort` for `cdp_port` and
//!   `MountainDebugREPLProbe_DefaultPort` for `repl_port`;
//!   `--Scenario-Argument` overrides them.
//! - `MUST` route every side effect through `Scenario::Adapter`,
//!   `Scenario::Fixture`, `Scenario::Log` or `Scenario::ProductionParity`; the
//!   runner declares no socket, child process or report format of its own.
//!
//! ## Limits
//!
//! - `DryRun` suppresses every mutating or launching action with `SKIP`; pure
//!   plan and log steps still execute.
//! - One scenario runs sequentially on the calling thread.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Context;

pub mod Entry;

pub mod Execute;

pub mod ExtensionSuite;

pub mod Outcome;

pub mod RunResult;

pub mod Script;

pub mod State;

pub mod Step;

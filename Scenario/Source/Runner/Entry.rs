//! # Scenario::Runner::Entry: resolve, run and step one declarative scenario
//!
//! ## Contract
//!
//! - `Resolve::Fn(Scenario:&str) -> Result<Definition, String>`: resolves
//!   `Scenario` as a built-in identifier or a TOML file path to a `Definition`.
//! - `Run::Fn(Land_Root, Scenario, DryRun, Overrides) ->
//!   Result<RunResult::Struct, String>`: runs one scenario to a finalized
//!   report through the shared pass-outcome cache; a verified pass replays its
//!   cached report and artifacts, failures never cache and negative-control or
//!   dry-run scenarios always execute.
//! - `Run_With_Mode::Fn(..., Bypass_Cache) -> Result<RunResult::Struct,
//!   String>`: the same run with an explicit cache bypass for Full/Release runs
//!   and callers that must execute uncached; telemetry still records the run.
//! - `Run_Steps::Fn(Land_Root, Definition, DryRun, Overrides) ->
//!   Result<RunResult::Struct, String>`: executes the declared steps of one
//!   resolved scenario into a finalized report, cleans up every stateful
//!   resource and folds the typed outcomes into the artifacts.
//!
//! ## Limits
//!
//! - One scenario per call; steps run sequentially on the calling thread.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Resolve;

pub mod Run;

pub mod Run_Steps;

pub mod Run_With_Mode;

//! # Run: one development run
//!
//! ## Contract
//!
//! - `Schema index:` declares the pieces of one development run: `Argument`
//!   (the environment-driven switches), `CLI` (the configuration-driven run),
//!   `Config` (the resolved configuration), `Environment` (the environment
//!   merge), `Error` (the failure enum), `Execute` (the standalone entry),
//!   `Fallback` (the fallback literals), `Log` (the status lines), `Process`
//!   (the development process) and `Profile` (the run profiles).
//! - `MUST` merge the environment once, in the stated order, then apply the
//!   explicit flag overrides (mechanism: `Environment` and `Config`).
//! - `MUST NOT` rename the development command, the environment variable names,
//!   the hot-reload flags or any printed line; they are the output contract
//!   (mechanism: the literals in `Argument`, `Fallback` and `Log`).
//! - `MUST` stop before the child process when `--DryRun` is true (mechanism:
//!   the `DryRun` branch in `CLI`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the run.
//! - Does not define a second resolution of the environment; `Environment` owns
//!   the merge.
//!
//! Because: a run is one transaction - resolve a profile into an environment,
//! start the development server, hand it the terminal - so the printed header,
//! the merged environment and the command cannot disagree.

pub mod Argument;

pub mod CLI;

pub mod Config;

pub mod Environment;

pub mod Error;

pub mod Execute;

pub mod Fallback;

pub mod Log;

pub mod Process;

pub mod Profile;

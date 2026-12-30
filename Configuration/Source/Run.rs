//! # Run: one development run
//!
//! ## Contract
//!
//! - `Schema index:` declares the pieces of one development run: `Entry`
//!   (`Execute`, the standalone entry), `Lifecycle` (`Process`/`Shutdown`, the
//!   development process) and `Setup` (`CLI`, the configuration-driven run);
//!   the argument set, resolved configuration, error, fallback literals,
//!   status lines, environment merge, switches, watcher and profiles live in
//!   the `RunArgument`, `RunConfig`, `RunError`, `RunFallback`, `RunLog`,
//!   `RunMerge`, `RunProfile`, `RunProfileModel`, `RunResolve`, `RunSwitch`,
//!   `RunWatcher` and `RunWorkbench` leaf crates.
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

pub mod Entry;

pub mod Lifecycle;

pub mod Setup;

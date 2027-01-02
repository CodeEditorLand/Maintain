//! # Run: one development run
//!
//! ## Contract
//!
//! - `Schema index:` declares `Setup` (`CLI`, `Launch` and `Resolve`, the
//!   configuration-driven run and its subcommands). The shared switches,
//!   variable names, default port, watcher, error type and workbench order live
//!   in the `RunSwitch`, `RunWatcher`, `RunError` and `RunWorkbench` leaf
//!   crates.
//! - `MUST` resolve the profile through `Build::Resolution::Plan::Resolve::Fn` and
//!   merge the environment once through `Configuration::Profile::CLI::Merge`
//!   then apply the explicit flag overrides (mechanism: the `Launch::Run`
//!   staged merge and `RunSwitch::Apply`).
//! - `MUST NOT` rename the development command, the environment variable names,
//!   the hot-reload flags or any printed line; they are the output contract
//!   (mechanism: the literals in `RunSwitch::Variable` and `Run::Setup::CLI`).
//! - `MUST` stop before the child process when `--DryRun` is true (mechanism:
//!   the `DryRun` branch in `Launch::Run`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//! - Does not define a second resolution of the environment or a second stage
//!   DAG; `Configuration::Profile::CLI::Merge` and `Build::Resolution::Plan`
//!   own them.
//!
//! Because: a run is one transaction - resolve a profile into an environment,
//! start the development server, hand it the terminal - so the printed header,
//! the merged environment and the command cannot disagree.

pub mod Setup;

//! # Run::Setup: the switches, CLI, configuration and profiles of a run
//!
//! ## Contract
//!
//! - `Schema index`: declares `CLI` (the configuration-driven run and its
//!   Launch/Resolve submodules). The run switches, variable names, default port,
//!   watcher, error type and workbench order live in the `RunSwitch`,
//!   `RunWatcher`, `RunError` and `RunWorkbench` leaf crates; profile
//!   resolution and the environment merge live in `Build::Resolution::Plan`
//!   and `Configuration::Profile::CLI::Merge`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod CLI;

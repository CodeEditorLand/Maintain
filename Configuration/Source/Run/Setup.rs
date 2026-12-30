//! # Run::Setup: the switches, CLI, configuration and profiles of a run
//!
//! ## Contract
//!
//! - `Schema index`: declares `CLI` (the configuration-driven run); the
//!   environment-driven switches live in the `RunArgument` leaf crate, the
//!   resolved configuration in `RunConfig` and the run profiles in
//!   `RunProfile`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod CLI;

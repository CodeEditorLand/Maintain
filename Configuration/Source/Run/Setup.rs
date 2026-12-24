//! # Run::Setup: the switches, CLI, configuration and profiles of a run
//!
//! ## Contract
//!
//! - `Schema index`: declares `Argument` (the environment-driven switches),
//!   `CLI` (the configuration-driven run), `Config` (the resolved
//!   configuration) and `Profile` (the run profiles).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Argument;

pub mod CLI;

pub mod Config;

pub mod Profile;

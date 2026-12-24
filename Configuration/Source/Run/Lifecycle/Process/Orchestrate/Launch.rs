//! # Run::Lifecycle::Process::Orchestrate::Launch: Launch leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Execute`, `Watcher`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Execute;

pub mod Watcher;

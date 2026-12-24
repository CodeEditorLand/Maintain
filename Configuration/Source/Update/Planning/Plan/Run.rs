//! # Update::Planning::Plan::Run: build and carry out an update plan
//!
//! ## Contract
//!
//! - `Schema index`: declares `Build` (build the plan one mode decides) and
//!   `Outcome` (the record of carrying one plan out).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Build;

pub mod Outcome;

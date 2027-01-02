//! # Performance::Metrics::Emit: process, pipeline and verification report emit owners
//!
//! ## Contract
//!
//! - `Schema index`: declares `Pipeline`, `Process`, `Support`, `Verification`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Pipeline;

pub mod Process;

pub mod Support;

pub mod Verification;

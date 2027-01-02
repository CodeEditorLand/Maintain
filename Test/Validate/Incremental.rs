//! # Test::Validate::Incremental: incremental verification outcome cache and report tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `Cache`, `Outcome`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Incremental/Cache.rs"]
pub mod Cache;

#[path = "Incremental/Outcome.rs"]
pub mod Outcome;

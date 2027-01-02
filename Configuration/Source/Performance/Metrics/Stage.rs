//! # Performance::Metrics::Stage: stage rows, cache-decision counts and outcome savings
//!
//! ## Contract
//!
//! - `Schema index`: declares `Cache_Counts`, `Outcome_Row`, `Outcome_Savings`,
//!   `Row`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Cache_Counts;

pub mod Outcome_Row;

pub mod Outcome_Savings;

pub mod Row;

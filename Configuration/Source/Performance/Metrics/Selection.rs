//! # Performance::Metrics::Selection: Gate/Validate and test selection projections
//!
//! ## Contract
//!
//! - `Schema index`: declares `Counts`, `Impact`, `Row`, `Test`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Counts;

pub mod Impact;

pub mod Row;

pub mod Test;

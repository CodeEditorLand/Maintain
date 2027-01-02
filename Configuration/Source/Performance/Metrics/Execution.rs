//! # Performance::Metrics::Execution: execution lane metrics rows
//!
//! ## Contract
//!
//! - `Schema index`: declares `Lane`, `Row`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Lane;

pub mod Row;

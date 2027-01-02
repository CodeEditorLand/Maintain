//! # Performance::Metrics::Budget::Test: unit tests for portable relative metrics budgets
//!
//! ## Contract
//!
//! - `Schema index`: declares `Evaluate`, `Gate`, `Row_Of`, `Table`, `Value`,
//!   `Verdict`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Evaluate;

pub mod Gate;

pub mod Row_Of;

pub mod Table;

pub mod Value;

pub mod Verdict;

//! # Performance::Metrics::Pipeline: Build::Pipeline report rows and typed savings
//!
//! ## Contract
//!
//! - `Schema index`: declares `Row`, `Savings`, `Stage_Row`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Row;

pub mod Savings;

pub mod Stage_Row;

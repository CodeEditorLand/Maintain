//! # Performance::Metrics::Store: metrics report and baseline stage-cache storage
//!
//! ## Contract
//!
//! - `Schema index`: declares `Baseline`, `Report`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Baseline;

pub mod Report;

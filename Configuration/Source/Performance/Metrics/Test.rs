//! # Performance::Metrics::Test: unit tests for the unified metrics report
//!
//! ## Contract
//!
//! - `Schema index`: declares `Build`, `Cache`, `Emit`, `Pipeline`, `Process`,
//!   `Record`, `Render`, `Savings`, `Stage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Build;

pub mod Cache;

pub mod Emit;

pub mod Pipeline;

pub mod Process;

pub mod Record;

pub mod Render;

pub mod Savings;

pub mod Stage;

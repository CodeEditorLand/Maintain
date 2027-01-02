//! # Test::Performance::Metrics: metrics report, pipeline, emit, sample and budget cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Budget`, `Emit`, `Pipeline`, `Report`, `Sample`, `Schema`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Metrics/Budget.rs"]
pub mod Budget;

#[path = "Metrics/Emit.rs"]
pub mod Emit;

#[path = "Metrics/Pipeline.rs"]
pub mod Pipeline;

#[path = "Metrics/Report.rs"]
pub mod Report;

#[path = "Metrics/Sample.rs"]
pub mod Sample;

#[path = "Metrics/Schema.rs"]
pub mod Schema;

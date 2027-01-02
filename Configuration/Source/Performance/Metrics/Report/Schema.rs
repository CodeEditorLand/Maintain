//! # Performance::Metrics::Report::Schema: schema tag of one unified metrics report
//!
//! ## Contract
//!
//! - `Const`: the unified metrics report schema tag
//!   (`land.performance.metrics/1`).
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Schema tag of one unified metrics report.
pub const Const: &str = "land.performance.metrics/1";

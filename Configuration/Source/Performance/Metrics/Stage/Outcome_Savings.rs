//! # Performance::Metrics::Stage::Outcome_Savings: per-run stage status and cache-decision savings for pipeline reports
//!
//! ## Contract
//!
//! - `Fn(&[Stage::Outcome_Row::Struct]) -> serde_json::Value`: per-run stage
//!   status and cache-decision savings for pipeline reports; the one
//!   aggregation behind `Build::Pipeline::Report::Struct::Cache_Savings`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Per-run stage status and cache-decision savings for pipeline reports: the
/// one aggregation behind `Build::Pipeline::Report::Struct::Cache_Savings`.
pub fn Fn(Rows: &[Stage_Outcome_Row]) -> serde_json::Value {
	serde_json::to_value(Pipeline_Savings::From_Rows(Rows))
		.unwrap_or(serde_json::Value::Null)
}

use crate::Performance::Metrics::{
	Pipeline::Savings::Struct as Pipeline_Savings,
	Stage::Outcome_Row::Struct as Stage_Outcome_Row,
};

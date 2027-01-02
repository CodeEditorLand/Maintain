//! # Performance::Metrics::Budget::Evaluate_JSON::Row_JSON: additive JSON projection of one evaluated budget row
//!
//! ## Contract
//!
//! - `Fn(&Result_Row::Struct) -> serde_json::Value`: additive JSON projection of
//!   one evaluated budget row.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Additive JSON projection of one evaluated budget row.
pub(crate) fn Fn(Row: &Result_Row) -> serde_json::Value {
	serde_json::json!({
		"baseline": Row.Baseline,
		"evaluation": Row.Evaluation.as_ref().map(Evaluation_JSON),
		"id": Row.ID,
		"measured": Row.Measured,
		"unit": Row.Unit,
	})
}

use super::Evaluation_JSON::Fn as Evaluation_JSON;

use crate::Performance::Metrics::Budget::Result_Row::Struct as Result_Row;

//! # Performance::Metrics::Budget::Value::Layout_Sum: sum one field across shared cache layout rows
//!
//! ## Contract
//!
//! - `Fn(&Report, Value) -> Option<u64>`: sum one field across the measured
//!   shared cache layout rows; an empty layout table has no telemetry and stays
//!   `Incomparable`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Sum one field across the measured shared cache layout rows; an empty
/// layout table has no telemetry and stays `Incomparable`.
pub(super) fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Value: impl Fn(&crate::Performance::Metrics::Cache::Layout::Struct) -> u64,
) -> Option<u64> {
	if Report.Cache_Layout.is_empty() {
		return None;
	}

	Some(Report.Cache_Layout.iter().map(Value).sum())
}

//! # Performance::Metrics::Budget::Support::Stage_Sum: sum one stage field over reported stage rows
//!
//! ## Contract
//!
//! - `Fn(&Report, Select) -> Option<u64>`: sum one stage field across the
//!   reported stage rows; an empty stage table has no telemetry and stays
//!   `Incomparable`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

pub(crate) fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Select: impl Fn(&crate::Performance::Metrics::Stage::Row::Struct) -> u64,
) -> Option<u64> {
	if Report.Stages.is_empty() {
		return None;
	}

	Some(Report.Stages.iter().map(|Each| Select(Each)).sum())
}

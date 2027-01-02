//! # Performance::Metrics::Budget::Support::Why_Count: count why-rebuilt occurrences of one reason
//!
//! ## Contract
//!
//! - `Fn(&Report, Reason) -> Option<u64>`: sum why-rebuilt counts over stage
//!   rows whose `Why` reason matches `Reason`; an empty stage table has no
//!   telemetry and stays `Incomparable`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

pub(crate) fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,
	Reason: &str,
) -> Option<u64> {
	if Report.Stages.is_empty() {
		return None;
	}

	Some(
		Report
			.Stages
			.iter()
			.flat_map(|Each| Each.Why.iter())
			.filter(|Each| Each.Reason == Reason)
			.map(|Each| Each.Count)
			.sum(),
	)
}

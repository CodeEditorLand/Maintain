//! # Performance::Metrics::Budget::Support::Stage_Prefix_Misses: count misses of stage rows matching a prefix
//!
//! ## Contract
//!
//! - `Fn(&Report, Prefix) -> Option<u64>`: sum `Misses` over stage rows whose
//!   `Stage` starts with `Prefix`; an empty stage table has no telemetry and
//!   stays `Incomparable`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

pub(crate) fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,
	Prefix: &str,
) -> Option<u64> {
	if Report.Stages.is_empty() {
		return None;
	}

	Some(
		Report
			.Stages
			.iter()
			.filter(|Each| Each.Stage.starts_with(Prefix))
			.map(|Each| Each.Misses)
			.sum(),
	)
}

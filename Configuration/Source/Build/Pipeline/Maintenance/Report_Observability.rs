//! # Build::Pipeline::Maintenance::Report_Observability: Snapshot the additive
//! shard-provenance and certificate-outcome report projections at `Root`; an
//! empty root leaves both unavailable (`None` -> JSON null) instead of
//! fabricating telemetry.

/// Snapshot the additive shard-provenance and certificate-outcome report
/// projections at `Root`; an empty root leaves both unavailable (`None` -> JSON
/// null) instead of fabricating telemetry.
pub(crate) fn Fn(
	Root: &Path,
) -> (Option<serde_json::Value>, Option<serde_json::Value>) {
	if Root.as_os_str().is_empty() {
		return (None, None);
	}

	(
		Some(crate::Provenance::Shard::Report_JSON(Root)),
		Some(crate::Validate::Certificate::Outcomes_JSON(Root)),
	)
}

use std::path::Path;

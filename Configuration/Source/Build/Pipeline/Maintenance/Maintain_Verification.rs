//! # Build::Pipeline::Maintenance::Maintain_Verification: One direct pipeline
//! run's verification cache maintenance: the shared generic prune evicts
//! stale/corrupt/excess rows in one pass; Full/Release `Force` runs skip
//! maintenance entirely to preserve uncached semantics. Ordinary
//! generated-output changes stay identity-keyed; cross-owner invalidation is
//! only driven by `Invalidate_Verification(Root, Changed)` with actual changed
//! paths. Returns the prune summary so the run report and metrics carry it.

/// One direct pipeline run's verification cache maintenance: the shared generic
/// prune evicts stale/corrupt/excess rows in one pass; Full/Release `Force`
/// runs skip maintenance entirely to preserve uncached semantics. Ordinary
/// generated-output changes stay identity-keyed; cross-owner invalidation is
/// only driven by `Invalidate_Verification(Root, Changed)` with actual changed
/// paths. Returns the prune summary so the run report and metrics carry it.
pub(crate) fn Fn(
	Root: &Path,

	Force: bool,
) -> Option<crate::Validate::Incremental::Prune_Report> {
	if Force {
		return None;
	}

	Some(Prune_Verification(Root))
}

use std::path::Path;

use crate::Build::Pipeline::{
	Maintenance::Prune_Verification::Fn as Prune_Verification,
};

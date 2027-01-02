//! # Provenance::Check::Verify::Fn_With: verify every provenance row and digest through one caller-owned derived read snapshot

/// Verify every provenance row and digest through one caller-owned derived
/// read snapshot.
pub fn Fn(
	Root: &Path,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Result<Vec<Finding>, String> {
	Fn_From_With::Fn(Root, &crate::Registry::Ledger::Fn(), Snapshot)
}

use std::path::Path;

use crate::Provenance::Check::Finding;

use super::Fn_From_With;

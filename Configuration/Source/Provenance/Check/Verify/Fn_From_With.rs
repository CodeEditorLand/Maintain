//! # Provenance::Check::Verify::Fn_From_With: verify every provenance row and digest over an explicit ledger view and one caller-owned derived read snapshot

/// Verify every provenance row and digest over an explicit ledger view and
/// one caller-owned derived read snapshot.
pub fn Fn(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Result<Vec<Finding>, String> {
	Ok(Fn_From_With_Shards::Fn(Root, Ledger, Snapshot, None)?.0)
}

use std::path::Path;

use crate::Provenance::Check::Finding;

use super::Fn_From_With_Shards;

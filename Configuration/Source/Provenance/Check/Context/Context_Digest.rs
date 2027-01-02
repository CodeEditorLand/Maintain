//! # Provenance::Check::Context::Context_Digest: semantic context digest of the ledger and certificate state

/// Semantic context digest of the ledger and certificate state one provenance
/// check verifies: every non-retired generator row and artifact row field,
/// each generator source's existence, and every declared certificate's content
/// digest plus current input/output Merkle section roots. Combined with the
/// fresh manifest base key and the stored manifest digest it proves the check
/// findings are unchanged, so the shared `Validate::Incremental` pass outcome
/// can be reused.
pub fn Fn(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> String {
	let Shard_Roots = Shard::Roots(Root).unwrap_or_default();

	Context_Digest_With::Fn(Root, Ledger, Snapshot, &Shard_Roots)
}

use std::path::Path;

use crate::Provenance::Shard;

use super::Context_Digest_With;

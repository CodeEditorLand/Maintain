//! # Build::Pipeline::Maintenance::Prune_Verification: Prune the shared
//! verification outcome ledger through its one generic owner
//! (`Test::Cache::Prune_Maintenance_Except`: removed test-suite paths, removed
//! manifest scenarios/certificates, retired shard rows and retired
//! `maintain-regenerate` stage checkpoint rows in one pass over every
//! verification namespace not owned by Gate or Validate
//! (`Generic_Prune_Excluded_Namespaces`); Gate-owned namespaces are pruned by
//! `Gate::Incremental::Prune_Owned` and Validate-owned namespaces by
//! `Validate::Prune_Ledger`), so `Regenerate::Run` needs no separate stage-id
//! prune and Validate rows are never pruned twice in one pipeline cycle.

/// Prune the shared verification outcome ledger through its one generic owner
/// (`Test::Cache::Prune_Maintenance_Except`: removed test-suite paths, removed
/// manifest scenarios/certificates, retired shard rows and retired
/// `maintain-regenerate` stage checkpoint rows in one pass over every
/// verification namespace not owned by Gate or Validate
/// (`Generic_Prune_Excluded_Namespaces`); Gate-owned namespaces are pruned by
/// `Gate::Incremental::Prune_Owned` and Validate-owned namespaces by
/// `Validate::Prune_Ledger`), so `Regenerate::Run` needs no separate stage-id
/// prune and Validate rows are never pruned twice in one pipeline cycle.
pub fn Fn(
	Root: &Path,
) -> crate::Validate::Incremental::Prune_Report {
	crate::Test::Cache::Prune_Maintenance_Except(
		Root,
		crate::Validate::Incremental::Generic_Prune_Excluded_Namespaces,
		crate::Validate::Incremental::Maximum_Entries,
	)
}

use std::path::Path;

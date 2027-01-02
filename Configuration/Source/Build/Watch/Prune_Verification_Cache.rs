//! # Build::Watch::Prune_Verification_Cache: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Prune_Verification_Cache` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Post-run verification cache prune for one watch cycle: the shared test
/// maintenance pass (removed test-suite, removed-manifest-scenario/certificate,
/// retired stage-checkpoint and retired shard rows included) in one collection
/// pass over every verification namespace not owned by Gate::Incremental or
/// Validate::Prune_Ledger (`Generic_Prune_Excluded_Namespaces`); Gate-owned and
/// Validate-owned namespaces are pruned once inside their own passes.
pub fn Fn(
	Root: &Path,
) -> crate::Test::Cache::Prune_Report {
	crate::Test::Cache::Prune_Maintenance_Except(
		Root,
		crate::Validate::Incremental::Generic_Prune_Excluded_Namespaces,
		crate::Test::Cache::Maximum_Entries,
	)
}


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;

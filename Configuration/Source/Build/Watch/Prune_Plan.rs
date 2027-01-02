//! # Build::Watch::Prune_Plan: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Prune_Plan` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Post-run verification cache maintenance for one watch cycle: one generic
/// prune of every verification namespace not owned by `Gate::Incremental` or
/// `Validate::Prune_Ledger` (`Generic_Prune_Excluded_Namespaces`) on cached,
/// changed, non-dry cycles; dry, unchanged and cache-bypassing plans
/// (Full/Release/`Full_Fallback`) skip it entirely.
pub fn Fn(
	Root: &Path,

	Plan: &Plan,

	DryRun: bool,
) -> Option<crate::Test::Cache::Prune_Report> {
	if DryRun || Plan.Is_Unchanged() || Plan.Bypasses_Cache() {
		return None;
	}

	Some(Prune_Verification_Cache(Root))
}


use super::Prune_Verification_Cache::Fn as Prune_Verification_Cache;
use super::Plan::Struct as Plan;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;

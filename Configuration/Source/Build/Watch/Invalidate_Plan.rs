//! # Build::Watch::Invalidate_Plan: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Invalidate_Plan` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Pre-run cache maintenance for one watch cycle. Dry runs, unchanged plans and
/// cache-bypassing plans (Full/Release/`Full_Fallback`) skip verification and
/// package-cache invalidation so uncached cycles never mutate verification
/// outcomes or package cache entries; scan cache invalidation still runs for
/// cache-bypassing plans so later cached cycles see fresh scans.
pub fn Fn(Root: &Path, Plan: &Plan, DryRun: bool) -> usize {
	if DryRun || Plan.Is_Unchanged() {
		return 0;
	}

	if Plan.Bypasses_Cache() {
		let _ = crate::Validate::Impact::Cross::Invalidate_Scan_Cache(
			Root,
			&Plan.Changed,
		);

		return 0;
	}

	Invalidate_Changed(Root, &Plan.Changed)
}


use super::Invalidate_Changed::Fn as Invalidate_Changed;
use super::Plan::Struct as Plan;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;

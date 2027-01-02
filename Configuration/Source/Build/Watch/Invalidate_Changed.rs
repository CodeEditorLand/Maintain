//! # Build::Watch::Invalidate_Changed: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Invalidate_Changed` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Pre-run cache maintenance for one watch cycle: invalidate the shared scan
/// cache, every cross-owner verification outcome and every cross-owner package
/// copy/stage cache entry for the changed paths (returns the number of
/// verification entries evicted; unrelated changes leave every cache entry
/// intact and non-package namespaces are never touched).
pub fn Fn(Root: &Path, Changed: &[String]) -> usize {
	let _ =
		crate::Validate::Impact::Cross::Invalidate_Scan_Cache(Root, Changed);

	let _ = crate::Build::Package::Cache::Invalidate_Cross_Owner(Root, Changed);

	crate::Test::Cache::Invalidate_Cross_Owner(Root, Changed)
}


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;

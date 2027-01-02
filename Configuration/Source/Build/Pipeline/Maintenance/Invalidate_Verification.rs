//! # Build::Pipeline::Maintenance::Invalidate_Verification: Cross-owner
//! verification and package-cache invalidation hook for callers that know
//! changed root-relative paths; unrelated paths return zero and leave every
//! cache entry intact. Returns the number of verification entries evicted;
//! package copy/stage markers are invalidated in the same call through
//! `Build::Package::Cache::Invalidate_Cross_Owner`.

/// Cross-owner verification and package-cache invalidation hook for callers
/// that know changed root-relative paths; unrelated paths return zero and
/// leave every cache entry intact. Returns the number of verification
/// entries evicted; package copy/stage markers are invalidated in the same
/// call through `Build::Package::Cache::Invalidate_Cross_Owner`.
pub fn Fn(Root: &Path, Changed: &[String]) -> usize {
	let _ = crate::Build::Package::Cache::Invalidate_Cross_Owner(Root, Changed);

	crate::Validate::Incremental::Invalidate_Cross_Owner(Root, Changed)
}

use std::path::Path;

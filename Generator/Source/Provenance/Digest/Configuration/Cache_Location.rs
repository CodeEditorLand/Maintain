//! # Provenance::Digest::Configuration::Cache_Location: whether an environment variable only selects cache location or tuning

/// Whether an environment variable only selects where cached artifacts live,
/// whether caching is enabled, or cache tuning, and therefore never changes
/// the bytes a stage produces.
pub(in crate::Provenance::Digest) fn Fn(Name: &str) -> bool {
	const FIXED: &[&str] = &[
		"LAND_SHARED_CACHE",
		"LAND_DERIVER_CACHE",
		"LAND_DERIVER_CACHE_DIR",
		"LAND_REACTOR_BUILD",
		"LAND_FACT_CACHE",
		"LAND_FACT_CACHE_DIR",
		"LAND_FACT_SCAN_THREADS",
	];

	// The family directory overrides and limits prefixes are owned by
	// `Hosted::Cache::Layout`, so a new cache family can never drift out of the
	// configuration-digest exclusion list.
	let Layout_Prefixes = Hosted::Cache::Layout::All()
		.iter()
		.flat_map(|Kind| [Kind.Limits_Prefix(), Kind.Override_Env()])
		.flatten();

	FIXED.iter().copied().chain(Layout_Prefixes).any(|Prefix| {
		Name == Prefix
			|| Name
				.strip_prefix(Prefix)
				.is_some_and(|Rest| Rest.starts_with('_'))
	})
}

//! # Provenance::Digest::Test::CacheLocationExcludesEveryLayoutFamilyPrefixAndOverride: cache location excludes every layout family prefix and override

#[test]
fn Fn() {
	for Kind in Hosted::Cache::Layout::All() {
		for Prefix in [Kind.Limits_Prefix(), Kind.Override_Env()]
			.into_iter()
			.flatten()
		{
			assert!(Cache_Location(Prefix), "prefix {Prefix}");

			assert!(
				Cache_Location(&format!("{Prefix}_MAX_ENTRIES")),
				"knob {Prefix}_MAX_ENTRIES"
			);
		}
	}

	assert!(Cache_Location("LAND_SCAN_CACHE"));

	assert!(Cache_Location("LAND_MOUNTAIN_SCRIPT_CACHE"));

	assert!(Cache_Location("LAND_REACTOR_BUILD_CACHE"));

	assert!(Cache_Location("LAND_DERIVER_CACHE_DIR"));

	assert!(!Cache_Location("LAND_SOMETHING_ELSE"));
}

use crate::Provenance::Digest::Configuration::Cache_Location::Fn as Cache_Location;

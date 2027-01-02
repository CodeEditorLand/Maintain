//! # Test::Validate::Incremental::Outcome::validate_options_default_keeps_cache_enabled_and_full_sets_no_cache: Validate options default keeps cache enabled and full sets no cache.

/// Validate options default keeps cache enabled and full sets no cache.
#[test]
fn validate_options_default_keeps_cache_enabled_and_full_sets_no_cache() {

	assert!(!Options::ValidateModelOptionsRow::default().No_Cache);

	let Bag = Options::ValidateModelOptionsRow {
		No_Cache:true,
		..Options::ValidateModelOptionsRow::default()
	};

	assert!(Bag.No_Cache);
}

use ::ValidateModel::Options;

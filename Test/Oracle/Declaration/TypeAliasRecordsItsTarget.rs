//! # Test::Oracle::Declaration::TypeAliasRecordsItsTarget: Assert a type alias records its target type text.

/// Assert a type alias records its target type text.
#[test]
fn Fn() {

	assert_eq!(
		crate::Support::Named::Fn(
			&crate::Support::Read::Fn(crate::Config::Fixture::Const),

			"Position"
		)
		.Target
		.as_deref(),

		Some("{ line: number; character: number }")
	);
}

use std::path::Path;

use LibraryMaintain::Oracle;

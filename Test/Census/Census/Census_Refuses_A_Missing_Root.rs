//! # Test::Census::Census::Census_Refuses_A_Missing_Root: Assert `Census::Fn::Fn` returns `Err` when the root does not exist.

use std::{fs, path::PathBuf};

use LibraryMaintain::Census;

/// Assert `Census::Fn::Fn` returns `Err` when the root does not exist.
#[test]
fn Fn() {
	assert!(
		Census::Fn::Fn(&std::env::temp_dir().join("land-census-missing-root"))
			.is_err()
	);
}

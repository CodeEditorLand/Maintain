//! # Test::Census::Census::Census_Refuses_A_Missing_Root: Assert `Census::Fn::Fn` returns `Err` when the root does not exist.

/// Assert `Census::Fn::Fn` returns `Err` when the root does not exist.
#[test]
fn Fn() {
	assert!(
		Census::Fn::Fn(&TestSupport::Scratch::File::Fn(
			"land-census",
			"missing-root",
			"",
		))
		.is_err()
	);
}

use std::{fs, path::PathBuf};

use LibraryMaintain::Census;

//! # Test::Boundary::Boundary::Maintain_Boundary_Passes: The Maintain boundary gate passes on the current tree.

/// The Maintain boundary gate passes on the current tree.
#[test]
fn Fn() {

	assert!(
		Boundary::Check::Fn(&crate::Support::Land_Root::Fn())
			.expect("boundary gate")
			.contains("plane Maintenance owner Maintain")
	);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;

//! # Test::Boundary::Boundary::All_Elements_Declare_Boundary: The cross-Element boundary audit passes on the current tree.

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;

/// The cross-Element boundary audit passes on the current tree.
#[test]
fn Fn() {
	let Root = crate::Support::Land_Root::Fn();

	let Detail = Boundary::Check::Fn::Check_Elements::Fn(&Root).expect("elements boundary");

	assert!(Detail.contains("17 Elements audited"), "{Detail}");
}

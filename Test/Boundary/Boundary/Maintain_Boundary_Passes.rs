//! # Test::Boundary::Boundary::Maintain_Boundary_Passes: The Maintain boundary gate passes on the current tree.

/// The Maintain boundary gate passes on the current tree.
#[test]
fn Maintain_Boundary_Passes() {
	let Root = crate::Support::Land_Root::Fn();

	let Detail = Boundary::Check::Fn(&Root).expect("boundary gate");

	assert!(Detail.contains("plane Maintenance owner Maintain"), "{Detail}");

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");
}

use ::Boundary;

//! # Test::Boundary::Boundary::Listed_Elements_Share_Boundary_Coverage: The thirteen listed Elements are covered by the shared Element audit.

/// The thirteen listed Elements are covered by the shared Element audit.
#[test]
fn Fn() {

	let Root = crate::Support::Land_Root::Fn();

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert_eq!(Summaries.len(), 17, "all Elements audited");

	for Name in [
		"Air", "Cache", "Common", "Echo", "Exchange", "Grove", "Mist", "Rest",

		"SideCar", "Sky", "Vine", "Wind", "Worker",
	] {
		let Each = Summaries
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("missing Element {Name}"));

		assert!(Each.Passed(), "{}", Each.Detail());
	}
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;

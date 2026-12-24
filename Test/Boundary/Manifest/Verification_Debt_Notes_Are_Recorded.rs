//! # Test::Boundary::Manifest::Verification_Debt_Notes_Are_Recorded: The Water, Wind and Maintain READMEs record their verification debt.

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;

/// The Water, Wind and Maintain READMEs record their verification debt.
#[test]
fn Fn() {
	let Root = crate::Support::Land_Root::Fn();

	for Relative in [
		"Element/Water/README.md",
		"Element/Wind/README.md",
		"Element/Maintain/README.md",
	] {
		let Text = std::fs::read_to_string(Root.join(Relative))
			.unwrap_or_else(|Error| panic!("read {Relative}: {Error}"));

		assert!(
			Text.contains("Verification debt:"),
			"{Relative} must record its verification debt"
		);
	}
}

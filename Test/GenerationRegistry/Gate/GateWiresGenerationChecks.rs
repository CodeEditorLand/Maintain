//! # Test::GenerationRegistry::Gate::GateWiresGenerationChecks: `Gate::Fn` wires all four generation checks.

/// `Gate::Fn` wires all four generation checks.
#[test]
fn Fn() {

	let Root = crate::Support::RepoRoot::Fn();

	let At = Root.join("Element/Maintain/Configuration/Source/Gate.rs");

	let Text = std::fs::read_to_string(&At)
		.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()));

	for Name in [
		"GenerationRegistryCheck",

		"GenerationCollisionCheck",

		"GenerationSpliceCheck",

		"GenerationProvenanceCheck",

		"GenerationProvenanceFreshnessCheck",
	] {
		assert!(
			Text.contains(&format!("\"{Name}\"")),

			"gate {Name} is not wired into Gate::Fn"
		);
	}
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::Gate;

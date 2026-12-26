//! # Test::GenerationRegistry::Ledger::OutputPathsHaveOneProducer: No output path or section has two producers.

/// No output path or section has two producers.
#[test]
fn Fn() {

	Gate::Generation::At::Generation_Collision_Check_At::Fn(
		&crate::Support::RepoRoot::Fn(),
	)
	.expect("every generated output has one producer");
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::Gate;

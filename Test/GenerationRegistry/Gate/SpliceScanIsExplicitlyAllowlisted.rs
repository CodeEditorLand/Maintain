//! # Test::GenerationRegistry::Gate::SpliceScanIsExplicitlyAllowlisted: The splice scan is explicitly allowlisted per source.

/// The splice scan is explicitly allowlisted per source.
#[test]
fn Fn() {

	Gate::Generation::At::Generation_Splice_Check_At::Fn(
		&crate::Support::RepoRoot::Fn(),
	)
	.expect("splice scan passes with the explicit allowlist");
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::Gate;

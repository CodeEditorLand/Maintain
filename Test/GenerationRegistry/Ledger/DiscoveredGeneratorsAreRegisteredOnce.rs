//! # Test::GenerationRegistry::Ledger::DiscoveredGeneratorsAreRegisteredOnce: Every discovered generator appears once with a matching source and producer.

/// Every discovered generator appears once with a matching source and producer.
#[test]
fn Fn() {

	Gate::Generation::At::Generation_Registry_Check_At::Fn(
		&crate::Support::RepoRoot::Fn(),
	)
	.expect("every discovered generator has exactly one registry row");
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::Gate;

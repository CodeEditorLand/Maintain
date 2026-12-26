//! # Test::Knowledge::FixtureEnvironment::Poison::Poison_Store_Row: A tampered store row changes the fixture, and an empty id is refused.

/// A tampered store row changes the fixture, and an empty id is refused.
#[test]
fn Fn() {

	if !crate::Support::Store::Fn().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Poison::Check::Poison_Store_Row::Fn(
		&crate::Support::Store::Fn(),
	)
	.expect("store poison");
}

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

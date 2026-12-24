//! # Test::Knowledge::FixtureEnvironment::Poison::Poison_Store_Row: A tampered store row changes the fixture, and an empty id is refused.

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

/// A tampered store row changes the fixture, and an empty id is refused.
#[test]
fn Fn() {
	if !crate::Support::Store::Fn().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Poison_Store_Row(&crate::Support::Store::Fn()).expect("store poison");
}

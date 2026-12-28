//! # Test::Knowledge::FixtureEnvironment::Poison::Poison_Source_Byte: One appended source byte changes the digest the environment compares.

/// One appended source byte changes the digest the environment compares.
#[test]
fn Fn() {

	if !crate::Support::Store::Fn().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Poison::Check::Poison_Source_Byte::Fn(
		&crate::Support::Store::Fn(),

		&crate::Support::Source::Fn(),
	)
	.expect("source poison");
}

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

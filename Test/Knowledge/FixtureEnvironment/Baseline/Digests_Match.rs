//! # Test::Knowledge::FixtureEnvironment::Baseline::Digests_Match: Every recorded source digest equals the module file's SHA-256.

/// Every recorded source digest equals the module file's SHA-256.
#[test]
fn Fn() {

	if !crate::Support::Store::Fn().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Verify::Digests_Match::Fn(
		&crate::Support::Store::Fn(),

		&crate::Support::Source::Fn(),
	)
	.expect("digests");
}

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

//! # Test::Knowledge::FixtureEnvironment::Baseline::Baseline: The fixture render is deterministic and its provenance resolves.

/// The fixture render is deterministic and its provenance resolves.
#[test]
fn Fn() {

	if !crate::Support::Store::Fn().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Verify::Baseline::Fn(
		&crate::Support::Store::Fn(),

		&crate::Support::Source::Fn(),
	)
	.expect("baseline");
}

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

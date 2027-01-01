//! # Test::Knowledge::FixtureEnvironment::Baseline::Baseline: The fixture render is deterministic and its provenance resolves.

/// The fixture render is deterministic and its provenance resolves.
#[test]
fn Fixture_Render_Is_Deterministic_And_Provenance_Resolves() {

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

use ::Fixture::Environment;

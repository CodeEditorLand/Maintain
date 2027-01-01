//! # Test::Knowledge::FixtureEnvironment::Poison::Poison_Source_Byte: One appended source byte changes the digest the environment compares.

/// One appended source byte changes the digest the environment compares.
#[test]
fn Poison_Source_Byte() {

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

use ::Fixture::Environment;

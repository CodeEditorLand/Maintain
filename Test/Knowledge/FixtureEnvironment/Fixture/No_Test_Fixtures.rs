//! # Test::Knowledge::FixtureEnvironment::Fixture::No_Test_Fixtures: No ingested row comes from a test fixture path.

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

/// No ingested row comes from a test fixture path.
#[test]
fn Fn() {
	if !crate::Support::Store::Fn().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::No_Test_Fixtures(&crate::Support::Store::Fn()).expect("no test fixtures");
}

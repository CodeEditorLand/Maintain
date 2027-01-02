//! # Test::Validate::Validator::Behavior::environment_registry_accepts_owner_reads_and_unique_rows: Environment registry accepts owner reads and unique rows.

/// Environment registry accepts owner reads and unique rows.
#[test]
fn environment_registry_accepts_owner_reads_and_unique_rows() {

	use Check::Environment_Registry::Run;

	let Fixture = Scratch("environment-registry-fresh");

	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Environment/Read.rs",

		"pub fn Read() -> Option<String> {\n\tstd::env::var(\"LAND_SAMPLE\").ok()\n}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	for Check_Name in ["registry-rows", "no-raw-environment-reads"] {
		assert!(
			Outcome.Results.iter().any(|Each| {
				Each.Check == Check_Name && Each.Level == Report::Level::Pass
			}),

			"missing pass `{Check_Name}`: {:?}",

			Outcome.Results
		);
	}

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;

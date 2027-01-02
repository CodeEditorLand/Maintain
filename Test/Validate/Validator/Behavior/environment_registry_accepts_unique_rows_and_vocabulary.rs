//! # Test::Validate::Validator::Behavior::environment_registry_accepts_unique_rows_and_vocabulary: Environment registry accepts unique rows and vocabulary rows.

/// Environment registry accepts unique rows and vocabulary rows.
#[test]
fn environment_registry_accepts_unique_rows_and_vocabulary() {
	use Check::Environment_Registry::Run;

	let Fixture = Scratch("environment-registry-fresh");

	let Options = Options::ValidateModelOptionsRow {
		Root: Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	for Check_Name in [
		"registry-rows",
		"vocabulary-rows",
		"no-hand-baked-key-lists",
	] {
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

use ::ValidateModel::{Options, Report};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;

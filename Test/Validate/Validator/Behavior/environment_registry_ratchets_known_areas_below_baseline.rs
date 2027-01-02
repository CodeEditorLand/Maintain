//! # Test::Validate::Validator::Behavior::environment_registry_ratchets_known_areas_below_baseline: Environment registry ratchets known areas below baseline.

/// Environment registry ratchets known areas below baseline.
#[test]
fn environment_registry_ratchets_known_areas_below_baseline() {

	use Check::Environment_Registry::Run;

	let Fixture = Scratch("environment-registry-ratchet");

	Write_Fixture(
		&Fixture,

		"Element/Rest/Source/Sample.ts",

		"export const First = process.env.LAND_ONE;\nexport const Second = process.env.LAND_TWO;\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let At_Baseline = Run(&Options);

	assert_eq!(At_Baseline.Counts().Error, 0, "{:?}", At_Baseline.Results);

	assert!(
		At_Baseline.Results.iter().all(|Each| {
			!(Each.Check == "environment-raw-stale"
				&& Each.Detail.contains("Element/Rest"))
		}),

		"a baselined area at its recorded count must not be reported stale: {:?}",

		At_Baseline.Results
	);

	assert!(
		At_Baseline.Results.iter().any(|Each| {
			Each.Check == "environment-raw-baseline"
				&& Each.Level == Report::Level::Info
				&& Each.Detail.contains(
					"2 raw environment read(s) remain in 1 ratcheted area(s)",
				)
		}),

		"{:?}",

		At_Baseline.Results
	);

	Write_Fixture(
		&Fixture,

		"Element/Rest/Source/Sample.ts",

		"export const First = process.env.LAND_ONE;\n",
	);

	let Below_Baseline = Run(&Options);

	assert_eq!(
		Below_Baseline.Counts().Error,

		0,

		"{:?}",

		Below_Baseline.Results
	);

	assert!(
		Below_Baseline.Results.iter().any(|Each| {
			Each.Check == "environment-raw-stale"
				&& Each.Level == Report::Level::Info
				&& Each.Detail.contains(
					"Element/Rest: 1 raw environment read(s) remain, below the recorded baseline 2; lower the baseline to 1",
				)
		}),

		"{:?}",

		Below_Baseline.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;

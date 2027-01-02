//! # Test::Validate::Validator::Scan::json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests: JSON boundary flags new internal JSON and allows fixtures and external manifests.

/// JSON boundary flags new internal JSON and allows fixtures and external manifests.
#[test]
fn json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests()

 {

	use Check::JSON_Boundary::Run;

	let Fixture = Scratch("json-boundary");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Generated/Data.json",

		"{}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Generated/package.json",

		"{}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Configuration/Validate/Derivations.json",

		"{}\n",
	);

	Write_Fixture(&Fixture, "Element/Maintain/Model/Other.json", "{}\n");

	Write_Fixture(
		&Fixture,

		".config/land/generated/Script.mjs",

		"console.log(1);\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 3, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-new-internal-json")

				&& Each.contains("Element/Sample/Source/Generated/Data.json")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-maintained-config-script")

				&& Each.contains(".config/land/generated/Script.mjs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-new-internal-json")

				&& Each.contains("Element/Maintain/Model/Other.json")
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Derivations.json") || Each.contains("package.json")
		}),

		"{Errors:?}"
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check == "legacy-internal-json"
		}),

		"the removed generation-ledger JSON leaves no legacy internal JSON: {:?}",

		Outcome.Results
	);

	let Clean = Scratch("json-boundary-clean");

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Generated/package.json",

		"{}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Configuration/Validate/Derivations.json",

		"{}\n",
	);

	Write_Fixture(
		&Clean,

		".config/land/generated/Clean.ts",

		"export const Clean = 1;\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-new-internal-json"
	}));

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-maintained-config-script"
	}));

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;

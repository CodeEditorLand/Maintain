//! # Test::Validate::Validator::Contract::defines_flags_forbidden_client_environment_reads_and_missing_define_owners: Defines flags forbidden client environment reads and missing define owners.

/// Defines flags forbidden client environment reads and missing define owners.
#[test]
fn defines_flags_forbidden_client_environment_reads_and_missing_define_owners()

{

	use Check::Defines::Run;

	let Fixture = Scratch("defines");

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",

		&std::fs::read_to_string(Root().join(
			"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
		))
		.expect("real define table"),
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Runtime/Bad.ts",

		"export const One = process.env.LAND_ONE;\nexport const Two = import.meta.env.LAND_TWO;\nexport const Three = globalThis.__LandTiers;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Runtime/Ok.ts",

		"export const Ok = import.meta.env.DEV;\n",
	);

	let Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("read Wind Defines.ts")

				&& Each.contains(
					"Element/Wind/Source/Configuration/Defines.ts is missing",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("read Sky astro.config.ts")

				&& Each.contains("Element/Sky/astro.config.ts is missing")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("client runtime env access")

				&& Each.contains(
					"Element/Sky/Source/Runtime/Bad.ts:1 process.env read in a client runtime module",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("client runtime env access")

				&& Each.contains(
					"Element/Sky/Source/Runtime/Bad.ts:2 import.meta.env.LAND_TWO is not a build-time define",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("ungated __LandTiers runtime read")

				&& Each.contains("Element/Sky/Source/Runtime/Bad.ts:3")
		}),

		"{Errors:?}"
	);

	assert!(!Errors.iter().any(|Each| Each.contains("Ok.ts")), "{Errors:?}");

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Core::Root::Fn as Root;
use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;

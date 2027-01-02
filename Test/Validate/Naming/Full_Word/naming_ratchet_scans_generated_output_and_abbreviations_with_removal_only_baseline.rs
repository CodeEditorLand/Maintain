//! # Test::Validate::Naming::Full_Word::naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline: Naming ratchet scans generated output and abbreviations with removal only baseline.

/// Naming ratchet scans generated output and abbreviations with removal only baseline.
#[test]
fn naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline()

 {

	use Check::Acronym_Naming::{Baseline_Relative, Run};

	let Fixture = Scratch("naming-generated");

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Library.rs",

		"fn LegacyConfig() {}\nfn NewParser() {}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Generated/Output.ts",

		"export const NewDir = 1;\n",
	);

	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		r#"{"Schema":2,"Words":[],"Abbreviations":["LegacyConfig"],"Action_Names":[],"Generated_Words":[],"Generated_Abbreviations":["StaleDir"],"Generated_Action_Names":[]}"#,
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	let Warnings:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Warning)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Warnings.iter().any(|Each| Each.contains("NewParser")),

		"{Warnings:?}"
	);

	assert!(
		Warnings.iter().any(|Each| Each.contains("NewDir")),

		"{Warnings:?}"
	);

	assert!(
		!Warnings.iter().any(|Each| Each.contains("LegacyConfig")),

		"{Warnings:?}"
	);

	assert_eq!(Outcome.Counts().Error, 0);

	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	assert_eq!(Run(&Update).Counts().Error, 0);

	let Baseline = std::fs::read_to_string(Fixture.join(Baseline_Relative))
		.expect("baseline");

	assert!(Baseline.contains("LegacyConfig"), "{Baseline}");

	assert!(!Baseline.contains("StaleDir"), "{Baseline}");

	assert!(!Baseline.contains("NewParser"), "{Baseline}");

	assert!(!Baseline.contains("NewDir"), "{Baseline}");

	let Second = Run(&Options);

	let Second_Warnings:Vec<String> = Second
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Warning)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Second_Warnings.iter().any(|Each| Each.contains("NewParser")),

		"{Second_Warnings:?}"
	);

	assert!(
		Second_Warnings.iter().any(|Each| Each.contains("NewDir")),

		"{Second_Warnings:?}"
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

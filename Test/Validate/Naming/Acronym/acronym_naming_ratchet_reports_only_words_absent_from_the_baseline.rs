//! # Test::Validate::Naming::Acronym::acronym_naming_ratchet_reports_only_words_absent_from_the_baseline: Acronym naming ratchet reports only words absent from the baseline.

/// Acronym naming ratchet reports only words absent from the baseline.
#[test]
fn acronym_naming_ratchet_reports_only_words_absent_from_the_baseline() {

	use Check::Acronym_Naming::{Baseline_Relative, Run};

	let Fixture = Scratch("acronym");

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Library.rs",

		"fn LegacyJson() {}\nfn NewGrpc() {}\n",
	);

	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		r#"{"Schema":2,"Words":["LegacyJson","StaleJson"]}"#,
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
		Warnings.iter().any(|Each| Each.contains("NewGrpc")),

		"{Warnings:?}"
	);

	assert!(
		!Warnings.iter().any(|Each| Each.contains("LegacyJson")),

		"{Warnings:?}"
	);

	assert_eq!(Outcome.Counts().Error, 0);

	// --UpdateBaseline is removal-only: it drops StaleJson and never adds
	// NewGrpc.
	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	assert_eq!(Run(&Update).Counts().Error, 0);

	let Baseline = std::fs::read_to_string(Fixture.join(Baseline_Relative))
		.expect("baseline");

	assert!(Baseline.contains("LegacyJson"), "{Baseline}");

	assert!(!Baseline.contains("StaleJson"), "{Baseline}");

	assert!(!Baseline.contains("NewGrpc"), "{Baseline}");

	let Second = Run(&Options);

	assert!(
		Second.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check.contains("NewGrpc")
		}),

		"{:?}",

		Second.Results.iter().map(|Each| &Each.Check).collect::<Vec<_>>()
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

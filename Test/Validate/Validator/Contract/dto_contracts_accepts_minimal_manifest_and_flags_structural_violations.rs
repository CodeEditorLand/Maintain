//! # Test::Validate::Validator::Contract::dto_contracts_accepts_minimal_manifest_and_flags_structural_violations: DTO contracts accepts minimal manifest and flags structural violations.

/// DTO contracts accepts minimal manifest and flags structural violations.
#[test]
fn dto_contracts_accepts_minimal_manifest_and_flags_structural_violations() {

	use Check::DTO_Contracts::Run;

	// The Common family table and the Mountain classification tables are
	// compile-time typed owners: the live repository proves their rows resolve,
	// and an empty root proves a missing source or output is still flagged.
	let Outcome = Run(&Default_Options());

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check
					== "Common DTO family table is structurally valid and every generated output exists"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check
					== "The Mountain DTO classification tables are valid, disjoint and every source path exists"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& (Each.Check == "Common DTO manifest"
					|| Each.Check == "Mountain DTO manifest")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Info
				&& Each.Check == "Common DTO inventory"
				&& Each.Detail == "26 families, 52 generated outputs"
		}),

		"{:?}",

		Outcome.Results
	);

	let Empty = Scratch("dto-contracts-missing");

	let Missing = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Empty.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Missing
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Common DTO manifest ::")

				&& Each.contains("does not exist")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Common DTO manifest ::")

				&& Each.contains("generated output")

				&& Each.contains("is missing")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Mountain DTO manifest ::")

				&& Each.contains("source file does not exist")
		}),

		"{Errors:?}"
	);

	let _ = std::fs::remove_dir_all(&Empty);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Core::Default_Options::Fn as Default_Options;
use crate::Support::Fixture::Scratch::Fn as Scratch;

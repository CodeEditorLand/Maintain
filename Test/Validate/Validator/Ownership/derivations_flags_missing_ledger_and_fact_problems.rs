//! # Test::Validate::Validator::Ownership::derivations_flags_missing_ledger_and_fact_problems: Derivations flags missing ledger and fact problems.

/// Derivations flags missing ledger and fact problems.
#[test]
fn derivations_flags_missing_ledger_and_fact_problems() {

	use Check::Derivations::Run_With;

	let Fixture = Scratch("derivations");

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Configuration/Validate/Derivations.json",

		"{\n\t\"Schema\": 1,\n\t\"Facts\": {\n\t\t\"Directory\": \"Element/Rest/Generated/Fact\",\n\t\t\"Generator\": \"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/FactTable/Tree.rs\",\n\t\t\"Meta\": \"meta.json\",\n\t\t\"MaxValueBytes\": 8388608\n\t},\n\t\"ProfileMatrix\": {\n\t\t\"Plan\": \"Target/Knowledge.redb#DerivedKnowledgeDCEPlan\",\n\t\t\"Descriptors\": \".config/land/generated/Profile_Descriptors.rs\",\n\t\t\"Pairings\": \".config/land/generated/pairings.toml\",\n\t\t\"MountainManifest\": \"Element/Mountain/Cargo.toml\"\n\t}\n}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run_With(&Options, None);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("derivation catalog ledger")

				&& Each.contains("LedgerRowsMissing")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("fact snapshot")

				|| Each.contains("fact scan coverage")

				|| Each.contains("read fact")
		}),

		"{Errors:?}"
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

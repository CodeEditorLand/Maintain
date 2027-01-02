//! # Test::Validate::Validator::Store::hand_defined_flags_new_table_and_stale_baseline: Hand defined flags new table and stale baseline.

/// Hand defined flags new table and stale baseline.
#[test]
fn hand_defined_flags_new_table_and_stale_baseline() {

	use Check::Hand_Defined::Run;

	let Fixture = Scratch("hand-defined");

	Write_Fixture(
		&Fixture,

		"Element/Maintain/FeatureCore/Source/New_Table.rs",

		"pub const ROWS:&[(&str, &str)] = &[\n\t(\"a\", \"b\"),\n\t(\"c\", \"d\"),\n\t(\"e\", \"f\"),\n];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/FeatureCore/Source/Registry.rs",

		"pub const ROWS:&[&str] = &[\"a\", \"b\", \"c\"];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Grove/Configuration/Source/Host/Runtime/APIBridge/APIBridgeImpl/Methods/Registration/New_Table.rs",

		"pub const ROWS:&[(&str, &str)] = &[\n\t(\"a\", \"b\"),\n\t(\"c\", \"d\"),\n\t(\"e\", \"f\"),\n];\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "hand-defined-table"
				&& Each.Detail.contains("New_Table.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "hand-defined-table"
				&& Each.Detail.contains("Registry.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "hand-defined-table"
				&& Each.Detail.contains("Methods/Registration/New_Table.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warn
				&& Each.Check == "stale-hand-defined-baseline"
		}),

		"{:?}",

		Outcome.Results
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

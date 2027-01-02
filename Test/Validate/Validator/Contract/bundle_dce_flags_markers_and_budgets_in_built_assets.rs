//! # Test::Validate::Validator::Contract::bundle_dce_flags_markers_and_budgets_in_built_assets: Bundle DCE flags markers and budgets in built assets.

/// Bundle DCE flags markers and budgets in built assets.
#[test]
fn bundle_dce_flags_markers_and_budgets_in_built_assets() {

	use Check::Bundle_DCE::Run;

	let Fixture = Scratch("bundle-dce");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Target/Static/App.js",

		"console.log(process.env.LAND);\nconst Value = import.meta.env.LAND;\n",
	);

	let Default = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Default.Counts().Error, 0, "{:?}", Default.Results);

	assert!(
		Default.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check
					== "DCE marker survives in bundle (may be a debug build)"
				&& Each.Detail.contains("process_env_in_client")
		}),

		"{:?}",

		Default.Results
	);

	assert!(
		Default.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check
					== "DCE marker survives in bundle (may be a debug build)"
				&& Each.Detail.contains("unresolved_import_meta_env")
		}),

		"{:?}",

		Default.Results
	);

	let Strict = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Strict:true,
		Max_Total_Bytes:Some(String::from("1")),
		Max_File_Bytes:Some(String::from("1")),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Strict
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("bundle total budget")

				&& Each.contains("> budget 1 bytes")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("bundle per-file budget")

				&& Each.contains("Element/Sky/Target/Static/App.js")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("DCE marker survives in bundle")

				&& Each.contains("process_env_in_client")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("DCE marker survives in bundle")

				&& Each.contains("unresolved_import_meta_env")
		}),

		"{Errors:?}"
	);

	let Required = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Directory:Some(String::from("Element/Missing/Static")),
		Require:true,
		..Options::ValidateModelOptionsRow::default()
	});

	assert!(
		Required.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "built Sky/Rest Static output"
				&& Each.Detail.contains("--Require was set")
		}),

		"{:?}",

		Required.Results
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

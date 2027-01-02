//! # Test::Validate::Validator::Behavior::execution_spawn_skips_cfg_test_owner_home_and_test_directories: Execution spawn skips cfg test owner home and test directories.

/// Execution spawn skips cfg test owner home and test directories.
#[test]
fn execution_spawn_skips_cfg_test_owner_home_and_test_directories() {

	use Check::Execution_Spawn::Run;

	let Fixture = Scratch("execution-spawn-skip");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/WithTests.rs",

		"pub fn Live() {}\n\n#[cfg(test)]\nmod Tests {\n\t#[test]\n\tfn Spawns() {\n\t\tstd::thread::spawn(|| {});\n\t}\n}\n\n#[cfg(all(test, feature = \"sample\"))]\nfn Helper() {\n\ttokio::spawn(async {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Execution/Sample.rs",

		"pub fn Spawn() {\n\tstd::thread::spawn(|| {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Test/Helper.rs",

		"pub fn Spawn() {\n\tstd::thread::spawn(|| {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Tests.rs",

		"pub fn Spawn() {\n\tstd::thread::spawn(|| {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Broken.rs",

		"pub fn Broken( {\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	assert_eq!(Outcome.Counts().Warning, 1, "{:?}", Outcome.Results);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Check == "execution-spawn-parse"
				&& Each.Level == Report::Level::Warning
				&& Each.Detail.contains("Element/Sample/Source/Broken.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Check == "no-raw-execution-construction"
				&& Each.Level == Report::Level::Pass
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

//! # Test::Validate::Validator::Behavior::execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files: Execution spawn flags new raw construction and ratchets legacy files.

/// Execution spawn flags new raw construction and ratchets legacy files.
// The Legacy baseline is empty after PluginSandbox/Prepare migrated to
// Hosted::Process, so every raw fixture hit is a new error and no legacy
// allowance row is reported; the test name stays stable for its
// VerificationMatrix anchor.
#[test]
fn execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files() {

	use Check::Execution_Spawn::Run;

	let Fixture = Scratch("execution-spawn");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/NewSite.rs",

		"pub fn Start() {\n\tstd::thread::spawn(|| {});\n\tlet Runtime = tokio::runtime::Runtime::new();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/RuntimeDrive.rs",

		"pub fn Drive(Handle: tokio::runtime::Handle) {\n\tHandle.spawn(async {});\n\tPlain.spawn(async {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Air/Configuration/Source/Authentication/AuthenticationService/Save/StartBackgroundTasks.rs",

		"pub fn Legacy() {\n\tstd::thread::spawn(|| {});\n\tstd::thread::spawn(|| {});\n}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 5, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/NewSite.rs:2")

				&& Each.contains("std::thread::spawn")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/NewSite.rs:3")

				&& Each.contains("tokio::runtime::Runtime::new")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/RuntimeDrive.rs:2")

				&& Each.contains("runtime method `.spawn`")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().all(|Each| !Each.contains("RuntimeDrive.rs:3")),

		"a plain receiver is not a runtime: {Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("StartBackgroundTasks.rs:2")

				&& Each.contains("std::thread::spawn")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("StartBackgroundTasks.rs:3")

				&& Each.contains("std::thread::spawn")
		}),

		"{Errors:?}"
	);

	assert!(
		Outcome
			.Results
			.iter()
			.all(|Each| Each.Check != "no-raw-execution-construction"),

		"a failing scan must not report the clean pass row: {:?}",

		Outcome.Results
	);

	assert!(
		Outcome
			.Results
			.iter()
			.all(|Each| Each.Check != "legacy-execution-construction"),

		"the Legacy baseline is empty, so no legacy row may be reported: {:?}",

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

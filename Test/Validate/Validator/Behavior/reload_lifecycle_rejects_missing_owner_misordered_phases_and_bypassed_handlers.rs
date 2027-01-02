//! # Test::Validate::Validator::Behavior::reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers: Reload lifecycle rejects missing owner misordered phases and bypassed handlers.

/// Reload lifecycle rejects missing owner misordered phases and bypassed handlers.
#[test]
fn reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers()

 {

	use Check::Reload_Lifecycle::Run;

	let Missing = Scratch("reload-lifecycle-missing");

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Missing.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Empty = Run(&Options);

	assert_eq!(Empty.Results.len(), 1, "{:?}", Empty.Results);

	assert_eq!(Empty.Results[0].Level, Report::Level::Error);

	assert_eq!(Empty.Results[0].Check, "lifecycle-owner");

	assert!(
		Empty.Results[0].Detail.contains("RunTime/Lifecycle.rs is missing")
	);

	Write_Fixture(
		&Missing,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle.rs",

		"pub mod Window_Reload;\npub mod Extension_Host_Restart;\npub mod Update_Restart;\npub mod Workspace_Reload;\n",
	);

	let Phase_Missing = Run(&Options);

	assert_eq!(Phase_Missing.Results.len(), 1, "{:?}", Phase_Missing.Results);

	assert_eq!(Phase_Missing.Results[0].Level, Report::Level::Error);

	assert_eq!(Phase_Missing.Results[0].Check, "phase-order");

	assert!(Phase_Missing.Results[0].Detail.contains("Phase.rs is missing"));

	let _ = std::fs::remove_dir_all(&Missing);

	let Fixture = Scratch("reload-lifecycle-reject");

	Write_Lifecycle_Fixture(&Fixture);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Phase.rs",

		"pub const Labels:&[&str] = &[\n\t\"quiesce\",\n\t\"save-persistence\",\n\t\"stop-process-supervisor\",\n\t\"release-session-scope\",\n\t\"readiness\",\n\t\"start\",\n\t\"restore\",\n];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle.rs",

		"pub mod Window_Reload;\npub mod Extension_Host_Restart;\npub mod Update_Restart;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Flow.rs",

		"pub const Flows:&[&str] = &[\n\t\"Window_Reload\",\n\t\"Extension_Host_Restart\",\n\t\"Update_Restart\",\n\t\"Workspace_Reload\",\n];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",

		"fn Canonical_Order_Is_Quiesce_Through_Restore() {}\nfn Stale_Generation_Is_Rejected_After_A_New_Run_Begins() {}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Lifecycle/HardKillCocoonImpl.rs",

		"pub fn Fn() {\n\tReleaseSessionScope::Fn();\n\tStopProcessSupervisor::Fn();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs",

		"pub fn Fn() {\n\tSpawn();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/Command/Bootstrap/Commands/CommandReloadWindow.rs",

		"pub fn Fn() {\n\tRunTime::Lifecycle::Window_Reload::Fn();\n\teval(\"location.reload()\");\n}\n",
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

	assert_eq!(Errors.len(), 7, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("phase-order") && Each.contains("\"readiness\"")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("flow-module")

				&& Each.contains("pub mod Workspace_Reload;")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("flow ::") && Each.contains("Debug_Service_Reload")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("state-machine-proofs")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("hard-kill-order")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("launch-release")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("window-reload") && Each.contains("location.reload()")
		}),

		"{Errors:?}"
	);

	assert_eq!(Outcome.Counts().Warning, 0, "{:?}", Outcome.Results);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Fixture::Write_Lifecycle_Fixture::Fn as Write_Lifecycle_Fixture;

//! # Test::Validate::Validator::Behavior::reload_lifecycle_reports_pending_handler_migration_as_warning: Reload lifecycle reports pending handler migration as warning.

/// Reload lifecycle reports pending handler migration as warning.
#[test]
fn reload_lifecycle_reports_pending_handler_migration_as_warning() {

	use Check::Reload_Lifecycle::Run;

	let Fixture = Scratch("reload-lifecycle-warning");

	Write_Lifecycle_Fixture(&Fixture);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs",

		"pub fn Fn() {\n\tInitializeCocoon::Fn();\n}\n",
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
			Each.Check == "pending-patch"
				&& Each.Level == Report::Level::Warning
				&& Each.Detail.contains("StarterKill.rs")

				&& Each.Detail.contains("Restart_Extension_Host")
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_file(Fixture.join(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs",
	))
	.expect("remove migrated handler");

	let Missing = Run(&Options);

	assert_eq!(Missing.Counts().Error, 0, "{:?}", Missing.Results);

	assert_eq!(Missing.Counts().Warning, 2, "{:?}", Missing.Results);

	assert!(
		Missing.Results.iter().any(|Each| {
			Each.Check == "pending-patch"
				&& Each.Detail.contains("handler file not found")
		}),

		"{:?}",

		Missing.Results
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
use crate::Support::Fixture::Write_Lifecycle_Fixture::Fn as Write_Lifecycle_Fixture;

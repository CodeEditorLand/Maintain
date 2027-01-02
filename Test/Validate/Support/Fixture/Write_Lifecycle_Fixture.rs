//! # Test::Validate::Support::Fixture::Write_Lifecycle_Fixture: Write the reload-lifecycle validator fixture tree.

/// Write the reload-lifecycle validator fixture tree.
pub(crate) fn Fn(Root:&std::path::Path) {

	let Source = "Element/Mountain/Configuration/Source";

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle.rs"),

		"pub mod Window_Reload;\npub mod Extension_Host_Restart;\npub mod Update_Restart;\npub mod Workspace_Reload;\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle/Phase.rs"),

		"pub const Labels:&[&str] = &[\n\t\"quiesce\",\n\t\"save-persistence\",\n\t\"stop-process-supervisor\",\n\t\"release-session-scope\",\n\t\"start\",\n\t\"readiness\",\n\t\"restore\",\n];\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle/Flow.rs"),

		"pub const Flows:&[&str] = &[\n\t\"Window_Reload\",\n\t\"Extension_Host_Restart\",\n\t\"Debug_Service_Reload\",\n\t\"Update_Restart\",\n\t\"Workspace_Reload\",\n];\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle/Test.rs"),

		"fn Canonical_Order_Is_Quiesce_Through_Restore() {}\nfn Stale_Generation_Is_Rejected_After_A_New_Run_Begins() {}\nfn History_Is_Bounded_And_Sequences_Monotonic() {}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/ProcessManagement/CocoonManagement/Lifecycle/HardKillCocoonImpl.rs"
		),

		"pub fn Fn() {\n\tStopProcessSupervisor::Fn();\n\tReleaseSessionScope::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs"
		),

		"pub fn Fn() {\n\tReleaseSessionScope::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/Command/Bootstrap/Commands/CommandReloadWindow.rs"),

		"pub fn Fn() {\n\tRunTime::Lifecycle::Window_Reload::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs"
		),

		"pub fn Fn() {\n\tRestart_Extension_Host();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/Relaunch.rs"
		),

		"pub fn Fn() {\n\tUpdate_Restart::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/Editor/Workspaces/EnterWorkSpace.rs"
		),

		"pub fn Fn() {\n\tWorkspace_Reload::Begin();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs"
		),

		"pub fn Fn() {\n\tFlow::Debug_Service_Reload();\n}\n",
	);
}

use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;

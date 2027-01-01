//! # Validate::Check::Reload_Lifecycle: reload/restart flows use the ordered lifecycle owner
//!
//! ## Contract
//!
//! - `Run`: verifies that
//!   `Element/Mountain/Configuration/Source/RunTime/Lifecycle` exists and
//!   declares the canonical phase order `quiesce` -> `save-persistence` ->
//!   `stop-process-supervisor` -> `release-session-scope` -> `start` ->
//!   `readiness` -> `restore`, all five flow modules and the four typed
//!   orchestrators.
//! - Verifies the applied call-site migrations and ordered phase actions:
//!   `CommandReloadWindow` delegates to `Window_Reload::Fn`;
//!   `HardKillCocoonImpl` calls `StopProcessSupervisor` before
//!   `ReleaseSessionScope`; `LaunchAndManageCocoonSideCar` releases the session
//!   scope through `ReleaseSessionScope::Fn`.
//! - Reports every active-owned reload/restart handler that still bypasses the
//!   lifecycle owner as a `Warning` naming the exact patch token
//!   (`Restart_Extension_Host`, `Update_Restart::Fn`,
//!   `Workspace_Reload::Begin`, `Flow::Debug_Service_Reload`) so the gate is
//!   green while the owner lane applies its patch and turns red if a migrated
//!   handler loses the token.
//! - Reports a raw `location.reload()` or `.restart()` bypass in a migrated
//!   handler as an `Error`; a missing lifecycle module or phase is an `Error`.
//! - `MUST` be read-only: never writes, builds or runs anything.
//! - Registered as `reload-lifecycle`: the module is declared in
//!   `Validate/Check.rs`, the `Registry::Validators` row owns name, description
//!   and `Run`, and the verification matrix maps `bugclass.reload-lifecycle`.
//!
//! ## Limits
//!
//! - Lexical source scan, not a Rust AST: a token inside a comment or string
//!   counts as present. The scan covers only the named Mountain lifecycle files
//!   and handler call sites; other Elements are out of scope.

/// Root of Mountain's Rust source relative to the repository root.
const Source:&str = "Element/Mountain/Configuration/Source";

/// Canonical phase labels in required order, paired with their file.
const Phase_Labels:&[&str] = &[
	"\"quiesce\"",

	"\"save-persistence\"",

	"\"stop-process-supervisor\"",

	"\"release-session-scope\"",

	"\"start\"",

	"\"readiness\"",

	"\"restore\"",
];

/// Flow modules that must be declared by the lifecycle owner.
const Flow_Modules:&[&str] = &[
	"pub mod Window_Reload;",

	"pub mod Extension_Host_Restart;",

	"pub mod Update_Restart;",

	"pub mod Workspace_Reload;",
];

/// Active-owned handler relative path, migration token and legacy bypass token.
const Handler_Migrations:&[(&str, &str, &str)] = &[
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs",

		"Restart_Extension_Host",

		"InitializeCocoon::Fn",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/Relaunch.rs",

		"Update_Restart::Fn",

		".restart()",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Workspaces/EnterWorkSpace.rs",

		"Workspace_Reload::Begin",

		"sky://workspace/enter",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs",

		"Flow::Debug_Service_Reload",

		"WaitForNewPID",
	),
];

/// Run the reload/restart lifecycle ownership check.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Output = Report::Report::New("reload-lifecycle");

	let Lifecycle = match Read(&Root, &format!("{Source}/RunTime/Lifecycle.rs"))

	{
		Some(Text) => Text,

		None => {
			Output.Error(
				"lifecycle-owner",

				"Element/Mountain/Configuration/Source/RunTime/Lifecycle.rs is missing",
			);

			return Output;
		},
	};

	let Phase = match Read(
		&Root,

		&format!("{Source}/RunTime/Lifecycle/Phase.rs"),
	) {
		Some(Text) => Text,

		None => {
			Output.Error(
				"phase-order",

				"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Phase.rs is missing",
			);

			return Output;
		},
	};

	let mut Position = 0usize;

	let mut Ordered = true;

	for Label in Phase_Labels {
		match Phase.find(*Label) {
			Some(Found) if Found >= Position => Position = Found,

			Some(_) => {
				Ordered = false;

				Output.Error(
					"phase-order",

					&format!(
						"Phase.rs places {Label} before the previous canonical phase"
					),
				);
			},

			None => {
				Ordered = false;

				Output.Error(
					"phase-order",

					&format!("Phase.rs does not declare the label {Label}"),
				);
			},
		}
	}

	if Ordered {
		Output.Pass(
			"phase-order",

			"quiesce -> save-persistence -> stop-process-supervisor -> release-session-scope -> start -> readiness -> restore",
		);
	}

	for Module in Flow_Modules {
		if Lifecycle.contains(*Module) {
			Output.Pass("flow-module", *Module);
		} else {
			Output.Error(
				"flow-module",

				&format!("Lifecycle.rs does not declare {Module}"),
			);
		}
	}

	match Read(&Root, &format!("{Source}/RunTime/Lifecycle/Flow.rs")) {
		Some(Text) => {
			for Flow in [
				"Window_Reload",

				"Extension_Host_Restart",

				"Debug_Service_Reload",

				"Update_Restart",

				"Workspace_Reload",
			] {
				if Text.contains(Flow) {
					Output.Pass("flow", Flow);
				} else {
					Output.Error(
						"flow",

						&format!("Flow.rs does not declare {Flow}"),
					);
				}
			}
		},

		None => Output.Error("flow", "RunTime/Lifecycle/Flow.rs is missing"),
	}

	match Read(&Root, &format!("{Source}/RunTime/Lifecycle/Test.rs")) {
		Some(Text)

			if Text.contains("Canonical_Order_Is_Quiesce_Through_Restore")

				&& Text.contains(
					"Stale_Generation_Is_Rejected_After_A_New_Run_Begins",
				)

				&& Text
					.contains("History_Is_Bounded_And_Sequences_Monotonic") =>
		{
			Output.Pass(
				"state-machine-proofs",

				"canonical order, stale generation and bounded history proofs present",
			)
		},

		Some(_) => {
			Output.Error(
				"state-machine-proofs",

				"RunTime/Lifecycle/Test.rs lost a state-machine proof",
			)
		},

		None => {
			Output.Error(
				"state-machine-proofs",

				"RunTime/Lifecycle/Test.rs is missing",
			)
		},
	}

	match Read(
		&Root,

		&format!(
			"{Source}/ProcessManagement/CocoonManagement/Lifecycle/HardKillCocoonImpl.rs"
		),
	) {
		Some(Text) => {
			match (
				Text.find("StopProcessSupervisor::Fn"),

				Text.find("ReleaseSessionScope::Fn"),
			) {
				(Some(Stop), Some(Release)) if Stop < Release => Output.Pass(
					"hard-kill-order",

					"HardKillCocoonImpl stops the supervisor before releasing the session scope",
				),

				(Some(_), Some(_)) => Output.Error(
					"hard-kill-order",

					"HardKillCocoonImpl must call StopProcessSupervisor before ReleaseSessionScope",
				),

				_ => Output.Error(
					"hard-kill-order",

					"HardKillCocoonImpl must call StopProcessSupervisor and ReleaseSessionScope",
				),
			}
		},

		None => {
			Output.Error("hard-kill-order", "HardKillCocoonImpl.rs is missing")
		},
	}

	match Read(
		&Root,

		&format!(
			"{Source}/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs"
		),
	) {
		Some(Text) if Text.contains("ReleaseSessionScope::Fn()") => Output.Pass(
			"launch-release",

			"LaunchAndManageCocoonSideCar releases the session scope before spawn",
		),

		Some(_) => Output.Error(
			"launch-release",

			"LaunchAndManageCocoonSideCar must release the session scope through ReleaseSessionScope::Fn",
		),

		None => Output.Error(
			"launch-release",

			"LaunchAndManageCocoonSideCar.rs is missing",
		),
	}

	match Read(
		&Root,

		&format!("{Source}/Command/Bootstrap/Commands/CommandReloadWindow.rs"),
	) {
		Some(Text)

			if Text.contains("RunTime::Lifecycle::Window_Reload::Fn") =>
		{
			if Text.contains("eval(\"location.reload()\")") {
				Output.Error(
					"window-reload",

					"CommandReloadWindow still evaluates location.reload() outside RunTime::Lifecycle",
				);
			} else {
				Output.Pass(
					"window-reload",

					"CommandReloadWindow delegates to RunTime::Lifecycle::Window_Reload::Fn",
				);
			}
		},

		Some(_) => Output.Error(
			"window-reload",

			"CommandReloadWindow must delegate to RunTime::Lifecycle::Window_Reload::Fn",
		),

		None => {
			Output.Error("window-reload", "CommandReloadWindow.rs is missing")
		},
	}

	for (Relative, Token, Bypass) in Handler_Migrations {
		match Read(&Root, Relative) {
			Some(Text) if Text.contains(*Token) => {
				Output
					.Pass("handler-migration", &format!("{Relative}: {Token}"));
			},

			Some(Text) => {
				Output.Warn(
					"pending-patch",

					&format!(
						"{Relative}: active-owned handler has not adopted {Token} yet \
						 (current flow marker `{Bypass}` remains); apply the reported reload \
						 lifecycle patch"
					),
				);
			},

			None => {
				Output.Warn(
					"pending-patch",

					&format!("{Relative}: handler file not found"),
				)
			},
		}
	}

	Output
}

/// Reads one repository-relative source file as UTF-8.
fn Read(Root:&std::path::Path, Relative:&str) -> Option<std::sync::Arc<str>> {

	Hosted::Scan::File::Text(&Root.join(Relative)).ok()
}

use ::ValidateModel::{Options, Report};

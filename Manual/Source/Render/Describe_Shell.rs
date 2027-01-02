//! # Manual::Render::Describe_Shell: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Describe_Shell` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Shell: &Shell) -> Vec<String> {
	let mut Parts: Vec<String> = Vec::new();

	Parts.push(Shell.Summary.clone());

	Parts.push(match Shell.Name.as_str() {
		"Browser" | "BrowserProxy" => Shell_Behavior("Browser"),

		"Electron" => Shell_Behavior("Electron"),

		"Node" => Shell_Behavior("Node"),

		"Bundled/Browser" | "Bundled/Electron" | "Bundled/Sessions"
		| "Bundled/Workbench" => Shell_Behavior("Tauri"),

		_ => format!("The shell is `{}`.", Shell.Name),
	});

	Parts.push(format!(
		"The shell page is `{}` and the workbench entry is `{}`.",
		Shell.ShellPage, Shell.WorkbenchEntry
	));

	Parts.push(format!(
		"With no `--Flavor`, this shell selects {}. Its default resolution sets Pack={}, Boot={}, LandRoute={}, TierIPC={}, TierExtensionHost={}, TierWebSocket={}, and TierRemoteProcedureCall={}.",

		Join_Flavor_Plain(&Shell.DefaultFlavor),

		Code_Or_Dash(&Shell.Pack),

		Code(if Shell.Boot { "true" } else { "false" }),

		Code_Or_Dash(&Shell.LandRoute),

		Code_Or_Dash(&Env_Value(&Shell.Environment, "TierIPC")),

		Code_Or_Dash(&Env_Value(&Shell.Environment, "TierExtensionHost")),

		Code_Or_Dash(&Env_Value(&Shell.Environment, "TierWebSocket")),

		Code_Or_Dash(&Env_Value(
			&Shell.Environment,

			"TierRemoteProcedureCall"
		))
	));

	Parts
}


use crate::Model::{Shell};

use super::Shell_Behavior::Fn as Shell_Behavior;
use super::Join_Flavor_Plain::Fn as Join_Flavor_Plain;
use super::Code::Fn as Code;
use super::Code_Or_Dash::Fn as Code_Or_Dash;
use super::Env_Value::Fn as Env_Value;

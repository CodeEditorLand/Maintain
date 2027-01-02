//! # Manual::Render::Launch_Profile: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Launch_Profile` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Profile: &Profile) -> Vec<String> {
	let Level = match Profile.CargoProfile.as_str() {
		"release" => "release",

		_ => "debug",
	};

	let mut Parts: Vec<String> = Vec::new();

	match Profile.Dimensions.Shell.as_str() {
		"Tauri" => {
			Parts.push(format!(
				"The native binary is `Element/Mountain/Target/{Level}/Mountain` (`.exe` on Windows). The Tauri bundle is under `Element/Mountain/Target/{Level}/bundle/`. Run from the app directory; resource resolution is relative to the executable.",
			));

			Parts.push(format!(
				"The shell is `{}` and the workbench entry is `{}`. The resolved `Pack={}` and `Boot={}` decide whether the bundled workbench is loaded directly.",

				Profile.Variant,

				Profile.Dimensions.Workbench,

				Code_Or_Dash(&Profile.Pack),

				if Profile.Boot { "true" } else { "false" }
			));
		},

		"Node" | "Browser" => {
			Parts.push(format!(
				"The build leaves the Rest tree at `Element/Rest/Target/Microsoft/VSCode/`. The shell is `{}` with workbench `{}`.",

				Profile.Variant, Profile.Dimensions.Workbench
			));

			if Profile.Rest == "Server" {
				Parts.push(String::from(
					"Start the server with Node: `node serve.js --start-server --host 127.0.0.1 --port <port> --without-connection-token --accept-server-license-terms --server-data-dir <dir>`. The same arguments are used by Mountain's server management.",
				));
			} else {
				Parts.push(String::from(
					"This route's Rest product is not `Server`, so `serve.js` is not guaranteed. Use the shell/workbench entry named by the preset and the generated static tree; headless and worker routes may have no HTTP entrypoint.",
				));
			}
		},

		"Electron" => {
			Parts.push(format!(
				"The build runs the Tauri pipeline and emits the native binary `Element/Mountain/Target/{Level}/Mountain` (`.exe` on Windows) with the Tauri resource set; package it as Tauri. The shell variant is `{}` and the workbench entry is `{}`.",

				Profile.Variant, Profile.Dimensions.Workbench
			));

			Parts.push(String::from(
				"The `Electron` shell label is a legacy Electron-compat shim on Tauri; no Electron runtime is used.",
			));
		},

		_ => {
			Parts.push(format!(
				"Launch through the `{}` shell. The workbench entry is `{}`.",
				Profile.Dimensions.Shell, Profile.Dimensions.Workbench
			));
		},
	}

	Parts
}


use crate::Model::{Profile};

use super::Code_Or_Dash::Fn as Code_Or_Dash;

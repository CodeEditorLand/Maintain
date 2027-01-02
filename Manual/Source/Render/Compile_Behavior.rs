//! # Manual::Render::Compile_Behavior: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Compile_Behavior` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Compile: &str) -> String {
	match Compile {
		"Static,ExtensionHost" => {
			String::from(
				"The build compiles static workbench assets and the extension host.",
			)
		},

		"Static,ExtensionHostWorker" => {
			String::from(
				"The build compiles static assets and a worker-based extension host.",
			)
		},

		"Static" => String::from("The build compiles static workbench assets."),

		"ExtensionHost" => {
			String::from("The build compiles the extension host only.")
		},

		"Desktop" => String::from("The build compiles the desktop workbench."),

		"IPC" => String::from("The build compiles the IPC workbench path."),

		"Server" => {
			String::from("The build compiles the server workbench path.")
		},

		_ => format!("The build compiles `{Compile}`."),
	}
}

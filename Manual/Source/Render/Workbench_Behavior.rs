//! # Manual::Render::Workbench_Behavior: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Workbench_Behavior` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Workbench: &str) -> String {
	match Workbench {
		"Bundled" => {
			String::from(
				"The workbench is a pre-bundled Vite/Astro asset tree; when `Boot=true` the shell loads that bundle directly.",
			)
		},

		"Embedded" => {
			String::from(
				"The workbench is embedded in the native app and served through Tauri's asset protocol.",
			)
		},

		"Static" => {
			String::from(
				"The workbench is static assets. The shell loads them directly or through the local server, depending on the route.",
			)
		},

		"None" => {
			String::from(
				"No workbench is started. This route is for headless/server or worker operation.",
			)
		},

		"Server" => String::from("The workbench is served by the Node server."),

		"RemoteWeb" => {
			String::from(
				"The workbench is a remote web client served by the server.",
			)
		},

		"Sky" => String::from("The Sky workbench route is used."),

		"Desktop" => String::from("The desktop workbench is used."),

		_ => format!("The workbench mode is `{Workbench}`."),
	}
}

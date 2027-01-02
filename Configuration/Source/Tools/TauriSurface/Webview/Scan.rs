//! # Tools::TauriSurface::Webview::Scan: scan one authored source file for Tauri webview API usage, calling `Add(Permission, Reason)` for every plugin command it requires.
//!
//! ## Contract
//!
//! - `Fn`: Scan one authored source file for Tauri webview API usage, calling
//!   `Add(Permission, Reason)` for every plugin command it requires.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Scan one authored source file for Tauri webview API usage, calling
/// `Add(Permission, Reason)` for every plugin command it requires.
///
/// # Errors
///
/// Returns a message on an `@tauri-apps/api/*` module the model does not
/// classify, so new usage is reviewed instead of silently under-granted.
pub fn Fn(
	Source: &str,

	File: &str,

	Add: &mut dyn FnMut(String, String),
) -> Result<(), String> {
	let APIImport =
		Hosted::Regex::Compile::Fn(r#"["']@tauri-apps/api/([a-z0-9-]+)["']"#)
			.expect("api import regex is valid");

	for Capture in APIImport.captures_iter(Source) {
		match &Capture[1] {
			"core" => continue,

			"event" => {
				Add(
					PermissionFor("event", "listen"),
					format!("{File}: @tauri-apps/api/event"),
				);

				Add(
					PermissionFor("event", "unlisten"),
					format!("{File}: @tauri-apps/api/event"),
				);

				Add(
					PermissionFor("event", "emit"),
					format!("{File}: @tauri-apps/api/event"),
				);

				if Hosted::Regex::Compile::Fn(r"\bemitTo\b|\bemit_to\b")
					.expect("emitTo regex is valid")
					.is_match(Source)
				{
					Add(
						PermissionFor("event", "emit_to"),
						format!("{File}: @tauri-apps/api/event emitTo"),
					);
				}

				continue;
			},

			Other => {
				return Err(format!(
					"{File}: unclassified Tauri API import \"@tauri-apps/api/{Other}\"; extend Maintain Tools TauriSurface before granting permissions"
				));
			},
		}
	}

	let PluginCall =
		Hosted::Regex::Compile::Fn(r"plugin:([a-z0-9-]+)\|([a-z0-9_]+)")
			.expect("plugin call regex is valid");

	for Capture in PluginCall.captures_iter(Source) {
		Add(
			PermissionFor(&Capture[1], &Capture[2]),
			format!("{File}: {}", &Capture[0]),
		);
	}

	if Source.contains("data-tauri-drag-region") {
		Add(
			PermissionFor("window", "start_dragging"),
			format!("{File}: data-tauri-drag-region"),
		);

		Add(
			PermissionFor("window", "internal_toggle_maximize"),
			format!("{File}: data-tauri-drag-region"),
		);
	}

	Ok(())
}

use crate::Tools::TauriSurface::Webview::Permission::Fn as PermissionFor;

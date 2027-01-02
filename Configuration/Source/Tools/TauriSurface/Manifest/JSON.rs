//! # Tools::TauriSurface::Manifest::JSON: render the typed Tauri surface manifest as pretty JSON with a trailing newline for in-memory inspection and tests; no file is written.
//!
//! ## Contract
//!
//! - `Fn`: Render the typed Tauri surface manifest as pretty JSON with a
//!   trailing newline for in-memory inspection and tests; no file is written.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Render the typed Tauri surface manifest as pretty JSON with a trailing
/// newline for in-memory inspection and tests; no file is written.
///
/// # Errors
///
/// Returns a source error from `Manifest::Derive::Fn` or a serialisation error.
pub fn Fn(Root: &std::path::Path) -> Result<String, String> {
	let Manifest = Manifest(Root)?;

	let mut Text = serde_json::to_string_pretty(&Manifest)
		.map_err(|Cause| format!("manifest serialisation: {Cause}"))?;

	Text.push('\n');

	Ok(Text)
}

use crate::Tools::TauriSurface::Manifest::Derive::Fn as Manifest;

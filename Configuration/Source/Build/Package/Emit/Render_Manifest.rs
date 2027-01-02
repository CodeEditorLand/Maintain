//! # Build::Package::Emit::Render_Manifest: render one package manifest as canonical JSON
//!
//! ## Contract
//!
//! - `Fn(Manifest)`: canonical pretty JSON with a trailing newline.
//!
//! ## Limits
//!
//! - Rendering only; writing lives in `Write_Manifest::Fn`.

/// Render one manifest as canonical pretty JSON with a trailing newline.
pub fn Fn(Manifest: &Package_Manifest) -> Result<String, String> {
	let mut Text = serde_json::to_string_pretty(Manifest)
		.map_err(|Why| format!("render package manifest: {Why}"))?;

	Text.push('\n');

	Ok(Text)
}

use crate::Build::Package::Schema::Package_Manifest;

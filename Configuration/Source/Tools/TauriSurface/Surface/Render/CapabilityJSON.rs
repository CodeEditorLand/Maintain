//! # Tools::TauriSurface::Surface::Render::CapabilityJSON: render one capability as tab-indented JSON with a trailing newline.
//!
//! ## Contract
//!
//! - `Fn`: Render one capability as tab-indented JSON with a trailing newline.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Render one capability as tab-indented JSON with a trailing newline.
pub(in crate::Tools::TauriSurface) fn Fn(
	Capability: &Capability,
) -> Result<String, String> {
	use serde::Serialize;

	let mut Buffer: Vec<u8> = Vec::new();

	let mut Serializer = serde_json::Serializer::with_formatter(
		&mut Buffer,
		serde_json::ser::PrettyFormatter::with_indent(b"\t"),
	);

	Capability
		.serialize(&mut Serializer)
		.map_err(|Cause| format!("capability serialisation: {Cause}"))?;

	let mut Text = String::from_utf8(Buffer)
		.map_err(|Cause| format!("capability serialisation: {Cause}"))?;

	Text.push('\n');

	Ok(Text)
}

use crate::Tools::TauriSurface::Surface::Capability::Struct as Capability;

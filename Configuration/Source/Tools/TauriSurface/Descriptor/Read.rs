//! # Tools::TauriSurface::Descriptor::Read: read and parse the Tauri security descriptor through the persistent parsed metadata cache (the single JSON descriptor read for the whole tool).
//!
//! ## Contract
//!
//! - `Fn`: Read and parse the Tauri security descriptor through the persistent parsed metadata cache (the single JSON descriptor read for the whole tool).
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Read and parse the Tauri security descriptor through the persistent parsed
/// metadata cache (the single JSON descriptor read for the whole tool).
pub(in crate::Tools::TauriSurface) fn Fn(Root: &std::path::Path) -> Result<Descriptor, String> {
	let Parsed = Hosted::Scan::File::Parsed::<Result<Descriptor, String>>(
		"tauri-descriptor",
		&Root.join(DESCRIPTOR),
		|Text| {
			serde_json::from_str::<Descriptor>(Text).map_err(|Cause| {
				format!("{DESCRIPTOR}: invalid JSON ({Cause})")
			})
		},
	)
	.map_err(|Cause| format!("{DESCRIPTOR}: {Cause}"))?;

	match Parsed.as_ref() {
		Ok(Value) => Ok(Value.clone()),

		Err(Why) => Err(Why.clone()),
	}
}

use crate::Tools::TauriSurface::Constant::Source::Descriptor::Const as DESCRIPTOR;
use crate::Tools::TauriSurface::Descriptor::Descriptor::Struct as Descriptor;

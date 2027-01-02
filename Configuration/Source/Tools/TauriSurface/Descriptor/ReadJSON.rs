//! # Tools::TauriSurface::Descriptor::ReadJSON: read and parse one JSON file through the persistent parsed metadata cache.
//!
//! ## Contract
//!
//! - `Fn`: Read and parse one JSON file through the persistent parsed metadata
//!   cache.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Read and parse one JSON file through the persistent parsed metadata cache.
pub(in crate::Tools::TauriSurface) fn Fn(
	Path: &std::path::Path,
) -> Result<serde_json::Value, String> {
	let Parsed =
		Hosted::Scan::File::Parsed::<Result<serde_json::Value, String>>(
			"tauri-json",
			Path,
			|Text| {
				serde_json::from_str(Text).map_err(|Cause| {
					format!("{}: invalid JSON ({Cause})", Path.display())
				})
			},
		)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	match Parsed.as_ref() {
		Ok(Value) => Ok(Value.clone()),

		Err(Why) => Err(Why.clone()),
	}
}

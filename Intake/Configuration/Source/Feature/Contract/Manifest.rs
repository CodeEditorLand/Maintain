//! # Feature::Contract::Manifest: the `[build-dependencies]` line
//!
//! ## Contract
//!
//! - `Fn(Required:&[&str], Path:&str) -> Result<String, String>`: the
//!   `[build-dependencies]` line for one Element's manifest.
//!
//! ## Limits
//!
//! - One leaf of `Feature::Contract`; the parent module owns the shared
//!   contract.

/// The `[build-dependencies]` line for one Element's manifest.
///
/// Emitted rather than written: the manifest belongs to the Element, and a tool
/// that rewrote it would be making a construction decision on the Element's
/// behalf.
///
/// # Errors
///
/// Returns `Err` for the same reasons as `Resolve`.
pub fn Fn(Required:&[&str], Path:&str) -> Result<String, String> {

	Ok(format!(
		"Maintain = {{ path = \"{}\", default-features = false, features = \
		 [{}] }}",
		Path,

		crate::Feature::Mechanism::Resolve::Fn(Required)?
			.iter()
			.map(|Each| format!("\"{}\"", Each))
			.collect::<Vec<String>>()
			.join(", ")
	))
}

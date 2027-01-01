//! # Manifest::Lock::Field: The quoted value of a `key = "..."` line.
//!
//! ## Contract
//!
//! - `Fn`: The quoted value of a `key = "..."` line.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Lock`; the parent module owns the shared contract.

/// The quoted value of a `key = "..."` line.
pub fn Fn(Line: &str, Prefix: &str) -> Option<String> {
	let Rest = Line.strip_prefix(Prefix)?;

	let End = Rest.rfind('"')?;

	Some(Rest[..End].to_string())
}

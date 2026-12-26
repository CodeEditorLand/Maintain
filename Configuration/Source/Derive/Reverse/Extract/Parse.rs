//! # Derive::Reverse::Extract::Parse: Parse one named top-level JSON value out of the TypeScript policy table.
//!
//! ## Contract
//!
//! - `Fn`: Parse one named top-level JSON value out of the TypeScript policy
//!   table.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Extract`; the parent module owns the shared
//!   contract.

/// Parse one named top-level JSON value out of the TypeScript policy table.
pub(crate) fn Fn<T:DeserializeOwned>(
	Text:&str,

	Name:&str,
) -> Result<T, String> {

	serde_json::from_str(
		crate::Derive::Reverse::Extract::JSON::Fn(Text, Name)
			.ok_or_else(|| format!("no `export const {Name}` JSON value"))?,
	)
	.map_err(|Each| format!("`{Name}` is not JSON: {Each}"))
}

use serde::de::DeserializeOwned;

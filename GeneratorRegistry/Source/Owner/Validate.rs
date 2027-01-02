//! # GeneratorRegistry::Owner::Validate: validate one Owner row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Owner` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Owner`; the parent owns the row contract.

/// Validates one owner row: Name and Root are required.
pub fn Fn(Body: &Owner) -> Result<(), String> {
	if Body.Name.trim().is_empty() || Body.Root.trim().is_empty() {
		return Err(format!(
			"generator-registry owner `{}`: Name and Root are required",
			Body.Name
		));
	}

	Ok(())
}

use crate::Owner::Struct as Owner;

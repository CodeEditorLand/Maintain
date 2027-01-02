//! # GeneratorRegistry::Derivation::Validate: validate one Derivation row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Derivation` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Derivation`; the parent owns the row contract.

/// Validates one derivation row: ID, Version and Description are required.
pub fn Fn(Body: &Derivation) -> Result<(), String> {
	if Body.ID.trim().is_empty()
		|| Body.Version.trim().is_empty()
		|| Body.Description.trim().is_empty()
	{
		return Err(format!(
			"generator-registry derivation `{}`: ID, Version and Description are required",
			Body.ID
		));
	}

	Ok(())
}

use crate::Derivation::Struct as Derivation;

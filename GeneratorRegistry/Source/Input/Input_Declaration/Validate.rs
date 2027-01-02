//! # GeneratorRegistry::Input::Input_Declaration::Validate: validate one Input_Declaration row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Input_Declaration` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Input::Input_Declaration`; the parent owns the row contract.

/// Validates one input declaration: Value is required.
pub fn Fn(
	Body: &Input_Declaration,
) -> Result<(), String> {
	if Body.Value.trim().is_empty() {
		return Err(String::from(
			"generator-registry input declaration: Value is required",
		));
	}

	Ok(())
}

use crate::Input::Input_Declaration::Struct as Input_Declaration;

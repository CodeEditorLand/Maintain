//! # GeneratorRegistry::CLI::CLI_Verb::Validate: validate one CLI_Verb row
//!
//! ## Contract
//!
//! - `Fn`: validates one `CLI_Verb` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::CLI::CLI_Verb`; the parent owns the row contract.

/// Validates one CLI verb row: Name and Description are required.
pub fn Fn(Body: &CLI_Verb) -> Result<(), String> {
	if Body.Name.trim().is_empty() || Body.Description.trim().is_empty() {
		return Err(format!(
			"generator-registry CLI verb `{}`: Name and Description are required",
			Body.Name
		));
	}

	Ok(())
}

use crate::CLI::CLI_Verb::Struct as CLI_Verb;

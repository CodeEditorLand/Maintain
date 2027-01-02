//! # GeneratorRegistry::Emission::Emission_Baseline::Validate: validate one Emission_Baseline row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Emission_Baseline` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Baseline`; the parent owns the row contract.

/// Validates one emission baseline row: Source is required and Count is
/// positive.
pub fn Fn(
	Body: &Emission_Baseline,
) -> Result<(), String> {
	if Body.Source.trim().is_empty() || Body.Count == 0 {
		return Err(format!(
			"generator-registry emission baseline `{}`: Source is required and Count must be positive",
			Body.Source
		));
	}

	Ok(())
}

use crate::Emission::Emission_Baseline::Struct as Emission_Baseline;

//! # GeneratorRegistry::Emission::Emission_Exemption::Validate: validate one Emission_Exemption row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Emission_Exemption` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Exemption`; the parent owns the row contract.

/// Validates one typed emission exemption: Source, Reason, Owner and Task are
/// required.
pub fn Fn(
	Body: &Emission_Exemption,
) -> Result<(), String> {
	if Body.Source.trim().is_empty()
		|| Body.Reason.trim().is_empty()
		|| Body.Owner.trim().is_empty()
		|| Body.Task.trim().is_empty()
	{
		return Err(String::from(
			"generator-registry emission exemption: Source, Reason, Owner and Task are required",
		));
	}

	Ok(())
}

use crate::Emission::Emission_Exemption::Struct as Emission_Exemption;

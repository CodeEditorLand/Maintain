//! # GeneratorRegistry::Generator::Validate: validate one Generator row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Generator` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator`; the parent owns the row contract.

/// Validates one generator row: identity, owner, producer, source, version,
/// schema, policy, status, model and Renderers are required.
pub fn Fn(Body: &Generator) -> Result<(), String> {
	if Body.ID.trim().is_empty()
		|| Body.Owner.trim().is_empty()
		|| Body.Producer.trim().is_empty()
		|| Body.Source.trim().is_empty()
		|| Body.Version.trim().is_empty()
		|| Body.Schema.trim().is_empty()
		|| Body.Policy.trim().is_empty()
		|| Body.Status.trim().is_empty()
		|| Body.Model.trim().is_empty()
		|| Body.Renderers.is_empty()
	{
		return Err(format!(
			"generator-registry generator `{}`: ID, Owner, Producer, Source, Version, Schema, Policy, Status, Model and Renderers are required",
			Body.ID
		));
	}

	Ok(())
}

use crate::Generator::Struct as Generator;

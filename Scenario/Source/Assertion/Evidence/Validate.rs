//! # Scenario::Assertion::Evidence::Validate: validate one Evidence row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Evidence` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Evidence`.

/// Validates one Evidence row: ID is required.
pub fn Fn(Body: &Evidence) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ScenarioEvidence: ID is required"));
	}

	Ok(())
}


use super::Struct::Struct as Evidence;

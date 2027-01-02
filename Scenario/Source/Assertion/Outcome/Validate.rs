//! # Scenario::Assertion::Outcome::Validate: validate one Outcome row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Outcome` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Outcome`.

/// Validates one Outcome row: Schema is required.
pub fn Fn(Body: &Outcome) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from("ScenarioOutcome: Schema is required"));
	}

	Ok(())
}


use super::Struct::Struct as Outcome;

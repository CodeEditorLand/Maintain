//! # Scenario::Assertion::Validate_Predicate: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Validate_Predicate` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Validates one predicate's operator and operand shape.
pub(super) fn Fn(
	Operator: &str,

	Operand: &Option<Value>,
) -> Result<(), String> {
	let Needs_Operand = !matches!(Operator, "truthy" | "falsy");

	if Needs_Operand && Operand.is_none() {
		return Err(format!(
			"assertion predicate `{Operator}` needs an operand"
		));
	}

	match Operator {
		"equals" | "not-equals" | "contains" | "not-contains"
		| "occurs-once" | "any-contains" | "none-contains" | "starts-with"
		| "ends-with" | "type-is" | "has-key" | "lacks-key" | "in"
		| "not-in" | "greater-than" | "greater-or-equal" | "less-than"
		| "less-or-equal" | "truthy" | "falsy" => {},
		Other => {
			return Err(format!(
				"assertion predicate has unknown operator `{Other}`"
			));
		},
	}

	match Operator {
		"any-contains" | "none-contains" | "starts-with" | "ends-with"
		| "type-is" | "has-key" | "lacks-key" | "occurs-once" => {
			if Operand.as_ref().and_then(Value::as_str).is_none() {
				return Err(format!(
					"assertion predicate `{Operator}` needs a string operand"
				));
			}
		},

		"greater-than" | "greater-or-equal" | "less-than" | "less-or-equal" => {
			if Operand.as_ref().and_then(Value::as_f64).is_none() {
				return Err(format!(
					"assertion predicate `{Operator}` needs a numeric operand"
				));
			}
		},

		"in" | "not-in" => {
			if !matches!(Operand, Some(Value::Array(_))) {
				return Err(format!(
					"assertion predicate `{Operator}` needs an array operand"
				));
			}
		},

		_ => {},
	}

	Ok(())
}


use serde_json::Value;

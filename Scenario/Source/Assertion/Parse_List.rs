//! # Scenario::Assertion::Parse_List: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Parse_List` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Parses a JSON assertion array (or one assertion object) and validates it.
pub fn Fn(Text: &str) -> Result<Vec<Assertion>, String> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return Ok(Vec::new());
	}

	let Parsed: Value = serde_json::from_str(Trimmed)
		.map_err(|Error| format!("assertions JSON: {Error}"))?;

	let mut Assertions: Vec<Assertion> = Vec::new();

	match Parsed {
		Value::Array(Items) => {
			for (Index, Item) in Items.into_iter().enumerate() {
				let Assertion: Assertion = serde_json::from_value(Item)
					.map_err(|Error| {
						format!("assertion {}: {Error}", Index + 1)
					})?;

				Assertion.Validate()?;

				Assertions.push(Assertion);
			}
		},

		Value::Object(_) => {
			let Assertion: Assertion = serde_json::from_value(Parsed)
				.map_err(|Error| format!("assertion: {Error}"))?;

			Assertion.Validate()?;

			Assertions.push(Assertion);
		},

		_ => {
			return Err(String::from(
				"assertions must be a JSON array or object",
			));
		},
	}

	Ok(Assertions)
}


use serde_json::Value;

use super::Rule::Enum as Assertion;

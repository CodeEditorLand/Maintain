//! # Scenario::Conformance::Invariant::Parse_List: parse and validate one JSON invariant array or object

/// Parses a JSON invariant array (or one invariant object) and validates it.
pub fn Fn(Text: &str) -> Result<Vec<Invariant>, String> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return Ok(Vec::new());
	}

	let Parsed: Value = serde_json::from_str(Trimmed)
		.map_err(|Error| format!("invariants JSON: {Error}"))?;

	let mut Invariants: Vec<Invariant> = Vec::new();

	match Parsed {
		Value::Array(Items) => {
			for (Index, Item) in Items.into_iter().enumerate() {
				let Invariant: Invariant = serde_json::from_value(Item)
					.map_err(|Error| {
						format!("invariant {}: {Error}", Index + 1)
					})?;

				Invariant.Validate()?;

				Invariants.push(Invariant);
			}
		},

		Value::Object(_) => {
			let Invariant: Invariant = serde_json::from_value(Parsed)
				.map_err(|Error| format!("invariant: {Error}"))?;

			Invariant.Validate()?;

			Invariants.push(Invariant);
		},

		_ => {
			return Err(String::from(
				"invariants must be a JSON array or object",
			));
		},
	}

	Ok(Invariants)
}

use serde_json::Value;

use super::Enum as Invariant;

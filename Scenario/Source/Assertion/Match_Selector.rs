//! # Scenario::Assertion::Match_Selector: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Match_Selector` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Whether one array element matches a filter.
pub(super) fn Fn(Item: &Value, Key: &str, Expected: &str) -> bool {
	let Candidate: Option<String> = match Item {
		Value::Object(Map) => {
			match Map.get(Key) {
				Some(Value::String(Text)) => Some(Text.clone()),

				Some(Value::Number(Number)) => Some(Number.to_string()),

				Some(Value::Bool(Flag)) => Some(Flag.to_string()),

				Some(Value::Null) | None => None,

				Some(Other) => Some(Other.to_string()),
			}
		},

		Value::String(Text) if Key == "value" || Key.is_empty() => {
			Some(Text.clone())
		},

		Value::Number(Number) if Key == "value" || Key.is_empty() => {
			Some(Number.to_string())
		},

		Value::Bool(Flag) if Key == "value" || Key.is_empty() => {
			Some(Flag.to_string())
		},

		_ => None,
	};

	Candidate.as_deref() == Some(Expected)
}


use serde_json::Value;

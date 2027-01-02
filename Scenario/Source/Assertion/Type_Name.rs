//! # Scenario::Assertion::Type_Name: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Type_Name` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// JSON type name used by `type-is`.
pub(super) fn Fn(Value: &Value) -> &'static str {
	match Value {
		Value::Null => "null",

		Value::Bool(_) => "boolean",

		Value::Number(_) => "number",

		Value::String(_) => "string",

		Value::Array(_) => "array",

		Value::Object(_) => "object",
	}
}


use serde_json::Value;

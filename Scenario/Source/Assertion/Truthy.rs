//! # Scenario::Assertion::Truthy: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Truthy` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// JSON truthiness used by the `truthy` / `falsy` predicates.
pub(super) fn Fn(Value: &Value) -> bool {
	match Value {
		Value::Null => false,

		Value::Bool(Flag) => *Flag,

		Value::Number(Number) => {
			Number.as_f64().map(|Number| Number != 0.0).unwrap_or(false)
		},

		Value::String(Text) => !Text.is_empty(),

		Value::Array(Items) => !Items.is_empty(),

		Value::Object(Map) => !Map.is_empty(),
	}
}


use serde_json::Value;

//! # Scenario::Runner::Step::Assertion::Is_Ready: Whether a JSON value is truthy for observer readiness polling.
//!
//! ## Contract
//!
//! - `Fn`: Whether a JSON value is truthy for observer readiness polling.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Assertion`; the parent module owns
//!   the shared contract.

/// Whether a JSON value is truthy for observer readiness polling.
pub(in crate::Runner) fn Fn(Value: &Value) -> bool {
	match Value {
		Value::Null => false,

		Value::Bool(Flag) => *Flag,

		Value::Number(Number) => {
			Number.as_f64().map(|Value| Value != 0.0).unwrap_or(false)
		},

		Value::String(Text) => !Text.is_empty(),

		Value::Array(Items) => !Items.is_empty(),

		Value::Object(Map) => !Map.is_empty(),
	}
}

use serde_json::Value;

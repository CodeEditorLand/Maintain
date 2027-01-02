//! # Scenario::Conformance::Observe::JSON::Number_At: numeric value at one JSON key

/// Numeric value at one JSON key.
pub(in crate::Conformance) fn Fn(Value: &Value, Key: &str) -> Option<f64> {
	Value.get(Key).and_then(Value::as_f64)
}

use serde_json::Value;

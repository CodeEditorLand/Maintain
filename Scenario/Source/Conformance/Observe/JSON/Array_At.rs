//! # Scenario::Conformance::Observe::JSON::Array_At: array items at one JSON key

/// Array items at one JSON key.
pub(in crate::Conformance) fn Fn<'A>(Value: &'A Value, Key: &str) -> Vec<&'A Value> {
	Value
		.get(Key)
		.and_then(Value::as_array)
		.map(|Items| Items.iter().collect())
		.unwrap_or_default()
}

use serde_json::Value;

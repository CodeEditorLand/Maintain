//! # Scenario::Conformance::Observe::JSON::Bool_At: boolean value at one JSON key

/// Boolean value at one JSON key.
pub(in crate::Conformance) fn Fn(Value: &Value, Key: &str) -> Option<bool> {
	Value.get(Key).and_then(Value::as_bool)
}

use serde_json::Value;

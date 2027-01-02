//! # Scenario::Conformance::Observe::JSON::Text_At: text value at one JSON key

/// Text value at one JSON key.
pub(in crate::Conformance) fn Fn(Value: &Value, Key: &str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
}

use serde_json::Value;

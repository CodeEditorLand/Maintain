//! # Codegen::Generator::Identity::Decode::Optional: one optional string field
//!
//! ## Contract
//!
//! - `Fn(Object:&serde_json::Map<String, serde_json::Value>, Key:&str) ->
//!   Option<String>`: one optional string field; a non-string value is treated
//!   as absent.

/// One optional string field.
pub fn Fn(
	Object:&serde_json::Map<String, serde_json::Value>,

	Key:&str,
) -> Option<String> {

	match Object.get(Key) {
		Some(serde_json::Value::String(Value)) => Some(Value.clone()),

		_ => None,
	}
}

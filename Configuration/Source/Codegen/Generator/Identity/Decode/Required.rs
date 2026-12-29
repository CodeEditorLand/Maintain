//! # Codegen::Generator::Identity::Decode::Required: one required string field
//!
//! ## Contract
//!
//! - `Fn(Object:&serde_json::Map<String, serde_json::Value>, Key:&str) ->
//!   Type<String>`: one required string field.
//! - Refuses a missing or non-string field as `Enum::Manifest`.

/// One required string field.
pub fn Fn(
	Object:&serde_json::Map<String, serde_json::Value>,

	Key:&str,
) -> Type<String> {
	match Object.get(Key) {
		Some(serde_json::Value::String(Value)) => Ok(Value.clone()),

		_ => {
			Err(Enum::Manifest(format!(
				"product.json: `{}` is missing or not a string",
				Key
			)))
		},
	}
}

use ::Generator::Runtime::Error::{Enum, Result::Type};

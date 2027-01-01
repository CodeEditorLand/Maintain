//! # CodegenIdentity::Identity::Decode::Required: one required string field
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
) -> ErrorResultType<String> {

	match Object.get(Key) {
		Some(serde_json::Value::String(Value)) => Ok(Value.clone()),

		_ => {
			Err(RuntimeErrorEnum::Manifest(format!(
				"product.json: `{}` is missing or not a string",

				Key
			)))
		},
	}
}

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

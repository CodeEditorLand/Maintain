//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Field::Str: read one string field from a JSON value
//!
//! ## Contract
//!
//! - `Fn(Value:&Value, Key:&str) -> String`: return the string field value, or
//!   the empty string when it is absent or not a string.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Field`; the parent
//!   module owns the shared contract.

/// Read one string field from a JSON value.
pub fn Fn(Value: &Value, Key: &str) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or_default().to_string()
}

use serde_json::Value;

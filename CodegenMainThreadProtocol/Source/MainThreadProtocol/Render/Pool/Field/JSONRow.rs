//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Field::JSONRow: serialize one JSON value compactly
//!
//! ## Contract
//!
//! - `Fn(Value:&Value) -> String`: serialize the value compactly and return the
//!   empty string when serialization fails.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Field`; the
//!   parent module owns the shared contract.

/// Serialize one JSON value compactly.
pub fn Fn(Value: &Value) -> String {
	serde_json::to_string(Value).unwrap_or_default()
}

use serde_json::Value;

//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Field::RowField: serialize one JSON row field compactly
//!
//! ## Contract
//!
//! - `Fn(Row:&Value, Name:&str) -> String`: serialize the named field, or
//!   `null` when absent.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Field`; the
//!   parent module owns the shared contract.

/// Serialize one JSON row field compactly.
pub fn Fn(Row: &Value, Name: &str) -> String {
	JSON_Row(Row.get(Name).unwrap_or(&Value::Null))
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::Field::JSONRow::Fn as JSON_Row;

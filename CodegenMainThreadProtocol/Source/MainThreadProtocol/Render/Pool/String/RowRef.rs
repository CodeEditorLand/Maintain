//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::String::RowRef: encode one row string field as a pool reference
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Row:&Value, Name:&str) -> String`: encode the named string
//!   field through `String::Ref::Fn`, or its JSON value or `null` when not a
//!   string.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::String`; the
//!   parent module owns the shared contract.

/// Encode one row string field as a pool reference.
pub fn Fn(Pool: &Pool, Row: &Value, Name: &str) -> String {
	match Row.get(Name) {
		Some(Value::String(Text)) => String_Ref(Pool, Text),

		Some(Other) => JSON_Row(Other),

		None => JSON_Row(&Value::Null),
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::JSONRow::Fn as JSON_Row,
	State::Struct as Pool,
	String::Ref::Fn as String_Ref,
};

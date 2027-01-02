//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::String::ArrayPositional: encode one string-array field as a positional literal
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Row:&Value, Name:&str) -> String`: encode each string item
//!   through `String::Ref::Fn` and non-strings through JSON into one bracketed
//!   positional array.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::String`; the
//!   parent module owns the shared contract.

/// Encode one string-array field as a positional literal.
pub fn Fn(Pool: &Pool, Row: &Value, Name: &str) -> String {
	let mut Items: Vec<String> = Vec::new();

	if let Some(Values) = Row.get(Name).and_then(Value::as_array) {
		for Value in Values {
			match Value.as_str() {
				Some(Text) => Items.push(String_Ref(Pool, Text)),

				None => Items.push(JSON_Row(Value)),
			}
		}
	}

	format!("[{}]", Items.join(","))
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::JSONRow::Fn as JSON_Row,
	State::Struct as Pool,
	String::Ref::Fn as String_Ref,
};

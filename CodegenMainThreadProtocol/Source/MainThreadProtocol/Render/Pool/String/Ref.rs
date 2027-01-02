//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::String::Ref: encode one string as a pool index or JSON literal
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Text:&str) -> String`: return the string's pool index when
//!   pooled, otherwise its JSON string literal.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::String`; the
//!   parent module owns the shared contract.

/// Encode one string as a pool index or JSON literal.
pub fn Fn(Pool: &Pool, Text: &str) -> String {
	match Pool.String_Index.get(Text) {
		Some(Index) => Index.to_string(),

		None => JSON_Row(&Value::String(Text.to_string())),
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::JSONRow::Fn as JSON_Row,
	State::Struct as Pool,
};

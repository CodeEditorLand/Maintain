//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row::Payload: encode one row's payload mapping as a pool index or null
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Row:&Value) -> String`: return the payload pool index or
//!   `null`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row`; the
//!   parent module owns the shared contract.

/// Encode one row's payload mapping as a pool index or null.
pub fn Fn(Pool: &Pool, Row: &Value) -> String {
	let Key = Row.get("Payload").map(JSON_Row).unwrap_or_default();

	Pool.Payload_Index
		.get(&Key)
		.map(|Index| Index.to_string())
		.unwrap_or_else(|| String::from("null"))
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::JSONRow::Fn as JSON_Row,
	State::Struct as Pool,
};

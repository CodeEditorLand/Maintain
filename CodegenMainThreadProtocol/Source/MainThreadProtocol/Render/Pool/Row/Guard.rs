//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row::Guard: encode one row's guard as a pool index or null
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Row:&Value) -> String`: return the guard pool index or
//!   `null`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row`; the
//!   parent module owns the shared contract.

/// Encode one row's guard as a pool index or null.
pub fn Fn(Pool: &Pool, Row: &Value) -> String {
	match Row.get("Guard") {
		None => String::from("null"),

		Some(Guard) => {
			if Guard.is_null() {
				String::from("null")
			} else {
				let Key = JSON_Row(Guard);

				Pool.Guard_Index
					.get(&Key)
					.map(|Index| Index.to_string())
					.unwrap_or_else(|| String::from("null"))
			}
		},
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::JSONRow::Fn as JSON_Row,
	State::Struct as Pool,
};

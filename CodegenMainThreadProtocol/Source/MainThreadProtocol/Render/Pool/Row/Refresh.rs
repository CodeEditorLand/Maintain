//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row::Refresh: encode one row's refresh route as a positional tuple or null
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Row:&Value) -> String`: encode the refresh route as
//!   `[Feature,SkyChannel,MountainEffect]`, its JSON value or `null`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row`; the
//!   parent module owns the shared contract.

/// Encode one row's refresh route as a positional tuple or null.
pub fn Fn(Pool: &Pool, Row: &Value) -> String {
	match Row.get("Refresh") {
		None => String::from("null"),

		Some(Refresh) => {
			if Refresh.is_null() {
				String::from("null")
			} else if Refresh.is_object() {
				format!(
					"[{},{},{}]",
					Row_String_Ref(Pool, Refresh, "Feature"),
					Row_String_Ref(Pool, Refresh, "SkyChannel"),
					Row_String_Ref(Pool, Refresh, "MountainEffect"),
				)
			} else {
				JSON_Row(Refresh)
			}
		},
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::JSONRow::Fn as JSON_Row,
	State::Struct as Pool,
	String::RowRef::Fn as Row_String_Ref,
};

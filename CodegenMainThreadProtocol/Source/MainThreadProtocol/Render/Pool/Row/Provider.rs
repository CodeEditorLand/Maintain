//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row::Provider: encode one row's provider-id owner as a positional tuple or null
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Row:&Value) -> String`: encode the provider-id owner as
//!   `[Key,MintedBy,Namespace]`, its JSON value or `null`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row`; the
//!   parent module owns the shared contract.

/// Encode one row's provider-id owner as a positional tuple or null.
pub fn Fn(Pool: &Pool, Row: &Value) -> String {
	match Row.get("ProviderIDOwner") {
		None => String::from("null"),

		Some(Provider) => {
			if Provider.is_null() {
				String::from("null")
			} else if Provider.is_object() {
				format!(
					"[{},{},{}]",
					Row_String_Ref(Pool, Provider, "Key"),
					Row_String_Ref(Pool, Provider, "MintedBy"),
					Row_String_Ref(Pool, Provider, "Namespace"),
				)
			} else {
				JSON_Row(Provider)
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

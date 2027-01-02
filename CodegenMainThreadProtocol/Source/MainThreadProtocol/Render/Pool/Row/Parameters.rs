//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row::Parameters: encode one method's parameters as positional tuples
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Value:&Value) -> String`: encode the parameter array as
//!   `[Name,Type,Optional,Rest]` tuples.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row`; the
//!   parent module owns the shared contract.

/// Encode one method's parameters as positional tuples.
pub fn Fn(Pool: &Pool, Value: &Value) -> String {
	let mut Items: Vec<String> = Vec::new();

	if let Some(Parameters) = Value.as_array() {
		for Parameter in Parameters {
			Items.push(format!(
				"[{},{},{},{}]",
				Row_String_Ref(Pool, Parameter, "Name"),
				Row_String_Ref(Pool, Parameter, "Type"),
				Row_Field(Parameter, "Optional"),
				Row_Field(Parameter, "Rest"),
			));
		}
	}

	format!("[{}]", Items.join(","))
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::RowField::Fn as Row_Field,
	State::Struct as Pool,
	String::RowRef::Fn as Row_String_Ref,
};

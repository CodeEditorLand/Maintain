//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row::Method: encode one method row as the positional value tuple
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Row:&Value) -> String`: encode all 24 method-row fields in
//!   order as one bracketed positional tuple.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row`; the
//!   parent module owns the shared contract.

/// Encode one method row as the positional value tuple.
pub fn Fn(Pool: &Pool, Row: &Value) -> String {
	let Fields = [
		Row_String_Ref(Pool, Row, "Shape"),
		Row_String_Ref(Pool, Row, "Method"),
		Row_String_Ref(Pool, Row, "Wire"),
		Row_String_Ref(Pool, Row, "Owner"),
		Row_String_Ref(Pool, Row, "Reason"),
		Parameters_Positional(
			Pool,
			Row.get("Parameters").unwrap_or(&Value::Null),
		),
		String_Array_Positional(Pool, Row, "TypeNames"),
		Row_String_Ref(Pool, Row, "ReturnType"),
		Row_Field(Row, "ReturnVoid"),
		Row_Field(Row, "Event"),
		Row_Field(Row, "Register"),
		Payload_Positional(Pool, Row),
		Row_Field(Row, "RawRelay"),
		Row_Field(Row, "MountainForward"),
		Row_String_Ref(Pool, Row, "StockReply"),
		Row_String_Ref(Pool, Row, "MountainReply"),
		Row_Field(Row, "RequiresReplyRouting"),
		Row_String_Ref(Pool, Row, "EventForwarding"),
		Refresh_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "SideEffect"),
		Provider_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "ObjectKey"),
		Guard_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "Origin"),
	];

	format!("[{}]", Fields.join(","))
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::RowField::Fn as Row_Field,
	Row::{
		Guard::Fn as Guard_Positional,
		Parameters::Fn as Parameters_Positional,
		Payload::Fn as Payload_Positional,
		Provider::Fn as Provider_Positional,
		Refresh::Fn as Refresh_Positional,
	},
	State::Struct as Pool,
	String::{
		ArrayPositional::Fn as String_Array_Positional,
		RowRef::Fn as Row_String_Ref,
	},
};

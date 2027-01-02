//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row::RawContract: encode one raw method contract as the positional value tuple
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool, Key:&str, Row:&Value) -> String`: encode the key and all
//!   13 raw-contract fields in order as one bracketed positional tuple.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row`; the
//!   parent module owns the shared contract.

/// Encode one raw method contract as the positional value tuple.
pub fn Fn(Pool: &Pool, Key: &str, Row: &Value) -> String {
	let Fields = [
		String_Ref(Pool, Key),
		Row_String_Ref(Pool, Row, "Owner"),
		String_Array_Positional(Pool, Row, "Shapes"),
		Row_Field(Row, "Ambiguous"),
		Row_Field(Row, "RawRelay"),
		Row_Field(Row, "MountainForward"),
		Row_String_Ref(Pool, Row, "StockReply"),
		Row_String_Ref(Pool, Row, "MountainReply"),
		Row_Field(Row, "RequiresReplyRouting"),
		Row_String_Ref(Pool, Row, "EventForwarding"),
		Row_String_Ref(Pool, Row, "SideEffect"),
		Guard_Positional(Pool, Row),
		Row_String_Ref(Pool, Row, "Origin"),
		Row_String_Ref(Pool, Row, "Reason"),
	];

	format!("[{}]", Fields.join(","))
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::RowField::Fn as Row_Field,
	Row::Guard::Fn as Guard_Positional,
	State::Struct as Pool,
	String::{
		ArrayPositional::Fn as String_Array_Positional,
		Ref::Fn as String_Ref,
		RowRef::Fn as Row_String_Ref,
	},
};

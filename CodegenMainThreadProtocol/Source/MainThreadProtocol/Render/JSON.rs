//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::JSON: pretty-print one JSON value with tab indentation
//!
//! ## Contract
//!
//! - `Fn(Value:&Value) -> String`: serialize the value with tab indentation and
//!   return the empty string when serialization fails.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Render`; the
//!   parent module owns the shared contract.

/// Pretty-print one JSON value with tab indentation.
pub fn Fn(Value: &Value) -> String {
	let mut Bytes: Vec<u8> = Vec::new();

	let mut Serializer = serde_json::Serializer::with_formatter(
		&mut Bytes,
		serde_json::ser::PrettyFormatter::with_indent(b"\t"),
	);

	if Value.serialize(&mut Serializer).is_err() {
		return String::new();
	}

	String::from_utf8(Bytes).unwrap_or_default()
}

use serde::Serialize;
use serde_json::Value;

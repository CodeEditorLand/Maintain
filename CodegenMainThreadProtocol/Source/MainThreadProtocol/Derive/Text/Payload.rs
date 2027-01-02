//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text::Payload: flatten one payload mapping to canonical text
//!
//! ## Contract
//!
//! - `Fn(Payload:&Value) -> String`: flatten `Object` fields (sorted by field),
//!   `ChatBuffers` argument index and other payload kinds into their canonical
//!   text.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text`;
//!   the parent module owns the shared contract.

/// Flatten one payload mapping to its canonical text.
pub fn Fn(Payload: &Value) -> String {
	let Kind = Str(Payload, "Kind");

	match Kind.as_str() {
		"Object" => {
			let mut Entries: Vec<String> = Payload
				.get("Fields")
				.and_then(Value::as_object)
				.map(|Fields| {
					Fields
						.iter()
						.map(|(Field, Index)| {
							format!(
								"{Field}={}",
								Index.as_u64().unwrap_or(u64::MAX)
							)
						})
						.collect()
				})
				.unwrap_or_default();

			Entries.sort();

			format!("Object:{}", Entries.join(","))
		},

		"ChatBuffers" => {
			format!(
				"ChatBuffers:{}",
				Payload
					.get("ArgumentIndex")
					.and_then(Value::as_u64)
					.unwrap_or(u64::MAX)
			)
		},

		Other => Other.to_string(),
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Derive::Field::Str::Fn as Str;

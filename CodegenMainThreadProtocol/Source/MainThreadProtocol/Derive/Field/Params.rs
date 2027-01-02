//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Field::Params: project one upstream method's parameters to JSON
//!
//! ## Contract
//!
//! - `Fn(Fact:&Store::Upstream::VSCodeProtocolMethod::Type) -> Vec<Value>`:
//!   project each upstream parameter to its `Name`, `Optional`, `Rest` and
//!   `Type` JSON object.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Field`; the parent
//!   module owns the shared contract.

/// Project one upstream method's parameters to JSON values.
pub fn Fn(Fact: &Store::Upstream::VSCodeProtocolMethod::Type) -> Vec<Value> {
	Fact.Params
		.iter()
		.map(|Param| {
			json!({
				"Name": Param.Name,
				"Optional": Param.Optional,
				"Rest": Param.Rest,
				"Type": Param.Type,
			})
		})
		.collect()
}

use serde_json::{Value, json};

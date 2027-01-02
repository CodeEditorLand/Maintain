//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::Guard: derive the ownership yield guard of an owner
//!
//! ## Contract
//!
//! - `Fn(Owner:&str) -> Value`: `NativeExtensionHostRPC`/`Stock` for
//!   StockRenderer, `OriginExtHost`/`Mountain` for Mountain and `null`
//!   otherwise.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Derive the ownership yield guard for an owner.
pub fn Fn(Owner: &str) -> Value {
	match Owner {
		"StockRenderer" => {
			json!({"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"})
		},

		"Mountain" => {
			json!({"Condition": "OriginExtHost", "YieldTo": "Mountain"})
		},

		_ => Value::Null,
	}
}

use serde_json::{Value, json};

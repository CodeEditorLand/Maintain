//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text::Guard: flatten one ownership guard to canonical text
//!
//! ## Contract
//!
//! - `Fn(Guard:Option<&Value>) -> String`: format `Condition|YieldTo`, or the
//!   empty string when the guard is absent or null.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text`;
//!   the parent module owns the shared contract.

/// Flatten one ownership guard to its canonical text.
pub fn Fn(Guard: Option<&Value>) -> String {
	match Guard {
		Some(Guard) if !Guard.is_null() => {
			format!("{}|{}", Str(Guard, "Condition"), Str(Guard, "YieldTo"),)
		},

		_ => String::new(),
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Derive::Field::Str::Fn as Str;

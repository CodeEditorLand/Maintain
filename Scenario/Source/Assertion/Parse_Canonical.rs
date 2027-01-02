//! # Scenario::Assertion::Parse_Canonical: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Parse_Canonical` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Parses a canonical key back into a JSON value for evidence.
pub(super) fn Fn(Text: &str) -> Value {
	serde_json::from_str::<Value>(Text)
		.unwrap_or_else(|_| Value::String(Text.to_string()))
}


use serde_json::Value;

//! # Scenario::Assertion::Canonical: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Canonical` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Canonical serialization used for multiset and uniqueness keys.
pub(super) fn Fn(Value: &Value) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| String::from("null"))
}


use serde_json::Value;

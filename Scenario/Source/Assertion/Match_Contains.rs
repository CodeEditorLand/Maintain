//! # Scenario::Assertion::Match_Contains: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Match_Contains` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Whether one element's string form contains `Needle`.
pub(super) fn Fn(Item: &Value, Needle: &str) -> bool {
	match Item {
		Value::String(Text) => Text.contains(Needle),

		Other => Canonical(Other).contains(Needle),
	}
}


use serde_json::Value;

use super::Canonical::Fn as Canonical;

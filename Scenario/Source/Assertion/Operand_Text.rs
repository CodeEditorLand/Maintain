//! # Scenario::Assertion::Operand_Text: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Operand_Text` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// The operand as text when it is a string.
pub(super) fn Fn(Operand: &Option<Value>) -> Option<String> {
	Operand.as_ref().and_then(Value::as_str).map(str::to_string)
}


use serde_json::Value;

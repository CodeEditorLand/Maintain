//! # Scenario::Assertion::Contains_Value: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Contains_Value` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Whether an array/object/string contains the operand.
pub(super) fn Fn(Actual: &Value, Operand: &Option<Value>) -> bool {
	let Some(Expected) = Operand else {
		return false;
	};

	match Actual {
		Value::String(Text) => {
			Expected
				.as_str()
				.map(|Needle| Text.contains(Needle))
				.unwrap_or(false)
		},

		Value::Array(Items) => {
			Items.iter().any(|Item| {
				Item == Expected
					|| Expected
						.as_str()
						.map(|Needle| Match_Contains(Item, Needle))
						.unwrap_or(false)
			})
		},

		Value::Object(Map) => {
			Expected.as_str().map(|Key| Map.contains_key(Key)).unwrap_or(false)
		},

		_ => Actual == Expected,
	}
}


use serde_json::Value;

use super::Match_Contains::Fn as Match_Contains;

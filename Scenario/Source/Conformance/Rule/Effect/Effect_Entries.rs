//! # Scenario::Conformance::Rule::Effect::Effect_Entries: entries of one effect ledger value

/// Entries of one effect ledger value.
pub(super) fn Fn(Value: &Value) -> Option<Vec<&Value>> {
	if let Some(Items) = Value.as_array() {
		return Some(Items.iter().collect());
	}

	if let Some(Items) = Value.get("entries").and_then(Value::as_array) {
		return Some(Items.iter().collect());
	}

	if let Some(Inner) = Value.get("value") {
		if let Some(Items) = Inner.as_array() {
			return Some(Items.iter().collect());
		}

		if let Some(Items) = Inner.get("entries").and_then(Value::as_array) {
			return Some(Items.iter().collect());
		}
	}

	None
}

use serde_json::Value;

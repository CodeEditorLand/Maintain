//! # Scenario::Conformance::Rule::Effect::Effect_Count: entry multiplicity of one effect ledger entry

/// Entry multiplicity of one effect ledger entry.
pub(super) fn Fn(Entry: &Value) -> Option<usize> {
	match Entry.get("count") {
		None | Some(Value::Null) => Some(1),

		Some(Value::Number(Number)) => {
			Number.as_u64().and_then(|Value| usize::try_from(Value).ok())
		},

		Some(_) => None,
	}
}

use serde_json::Value;

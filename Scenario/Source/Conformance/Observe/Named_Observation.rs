//! # Scenario::Conformance::Observe::Named_Observation: resolve one named observation with nested actual fallback

/// Resolve one named observation with nested actual fallback.
pub(in crate::Conformance) fn Fn<'A>(
	Observations: &'A BBTreeMap<String, Value>,

	Name: &str,
) -> Result<&'A Value, String> {
	if let Some(Value) = Observations.get(Name) {
		return Ok(Value);
	}

	if Name != "actual" {
		if let Some(Value) =
			Observations.get("actual").and_then(|Actual| Actual.get(Name))
		{
			return Ok(Value);
		}
	}

	Err(format!("observation `{Name}` was not captured"))
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

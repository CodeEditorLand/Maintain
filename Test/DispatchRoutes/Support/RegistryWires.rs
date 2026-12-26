//! # Test::DispatchRoutes::Support::RegistryWires: Read every `WireName` row from `HandlerRegistry.json`.

/// Read every `WireName` row from `HandlerRegistry.json`.
pub(crate) fn Fn(Text:&str) -> Result<BTreeSet<String>, String> {

	let Value:serde_json::Value =
		serde_json::from_str(Text).map_err(|Cause| Cause.to_string())?;

	let Rows =
		Value.get("Handlers").and_then(|Each| Each.as_array()).ok_or_else(
			|| "HandlerRegistry.json has no Handlers array".to_string(),
		)?;

	let mut Wires = BTreeSet::new();

	for Row in Rows {
		if let Some(Wire) = Row.get("WireName").and_then(|Each| Each.as_str()) {
			Wires.insert(Wire.to_string());
		}
	}

	Ok(Wires)
}

use std::collections::BTreeSet;

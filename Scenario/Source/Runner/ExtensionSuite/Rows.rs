//! # Scenario::Runner::ExtensionSuite::Rows: The manifest `extensions.suites` launch rows, filtered by the requested suite ids (all rows when `Selected` is empty).
//!
//! ## Contract
//!
//! - `Fn`: The manifest `extensions.suites` launch rows, filtered by the
//!   requested suite ids (all rows when `Selected` is empty).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::ExtensionSuite`; the parent module owns the
//!   shared contract.

/// The manifest `extensions.suites` launch rows, filtered by the requested
/// suite ids (all rows when `Selected` is empty).
pub fn Fn(
	Manifest: &Value,

	Selected: &[String],
) -> Result<Vec<Value>, String> {
	let Some(Suites) = Manifest
		.get("extensions")
		.and_then(|Extensions| Extensions.get("suites"))
		.and_then(Value::as_array)
	else {
		return Err(String::from(
			"manifest has no extensions.suites rows: stage the tree with a TestStage Rest binary (LandTestMode=1, LandTestRoots=all)",
		));
	};

	let mut Rows: Vec<Value> = Vec::new();

	for Suite in Suites {
		let ID = Suite.get("id").and_then(Value::as_str).unwrap_or("");

		if ID.is_empty() {
			return Err(String::from("manifest suite row has no id"));
		}

		if !Selected.is_empty()
			&& !Selected.iter().any(|Each| Each.as_str() == ID)
		{
			continue;
		}

		Rows.push(Suite.clone());
	}

	if Rows.is_empty() {
		return Err(format!(
			"manifest has no suite row matching {}",
			Selected.join(", ")
		));
	}

	Ok(Rows)
}

use serde_json::Value;

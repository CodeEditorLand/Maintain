//! # Scenario::Assertion::JSON_Schema: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::JSON_Schema` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Emits the standalone outcome JSON Schema artifact.
pub fn Fn() -> String {
	let Schema = json!({
		"$defs": {
			"Assertion": Schema_Value(),
			"Outcome": Outcome_Schema_Value()
		},
		"$id": OUTCOME_SCHEMA,
		"$ref": "#/$defs/Outcome",
		"$schema": "https://json-schema.org/draft/2020-12/schema",
		"description": "Typed assertion evidence emitted by Maintain Test --Scenario.",
		"title": "Land verification outcome"
	});

	let mut Text = serde_json::to_string_pretty(&Schema)
		.unwrap_or_else(|_| String::from("{}"));

	Text.push('\n');

	Text
}


use serde_json::json;

use super::Schema_Value::Fn as Schema_Value;
use super::Outcome_Schema_Value::Fn as Outcome_Schema_Value;
use super::Outcome_Schema::Const as OUTCOME_SCHEMA;

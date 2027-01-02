//! # Scenario::Assertion::Outcome_Schema_Value: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Outcome_Schema_Value` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Emits the JSON Schema of one `land.verification.outcome/1` document.
pub fn Fn() -> Value {
	json!({
		"$id": OUTCOME_SCHEMA,
		"additionalProperties": false,
		"properties": {
			"generatedAt": {"type": "string"},
			"observation": {"type": "string"},
			"results": {
				"items": {
					"additionalProperties": false,
					"properties": {
						"actual": {},
						"expected": {},
						"id": {"type": "string"},
						"kind": {"type": "string"},
						"message": {"type": "string"},
						"pass": {"type": "boolean"},
						"path": {"type": "string"}
					},
					"required": [
						"id",
						"kind",
						"expected",
						"actual",
						"pass",
						"message"
					],
					"type": "object"
				},
				"type": "array"
			},
			"scenarioId": {"type": "string"},
			"schema": {"const": OUTCOME_SCHEMA},
			"stepId": {"type": "string"},
			"summary": {
				"additionalProperties": false,
				"properties": {
					"failed": {"minimum": 0, "type": "integer"},
					"passed": {"minimum": 0, "type": "integer"},
					"total": {"minimum": 0, "type": "integer"}
				},
				"required": ["total", "passed", "failed"],
				"type": "object"
			},
			"verdict": {"enum": ["PASS", "FAIL"]}
		},
		"required": [
			"schema",
			"scenarioId",
			"stepId",
			"generatedAt",
			"results",
			"summary",
			"verdict"
		],
		"title": "Land verification outcome",
		"type": "object"
	})
}


use serde_json::{Value, json};

use super::Outcome_Schema::Const as OUTCOME_SCHEMA;

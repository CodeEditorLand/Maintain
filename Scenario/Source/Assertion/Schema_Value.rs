//! # Scenario::Assertion::Schema_Value: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Schema_Value` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Emits the JSON Schema of one assertion.
pub fn Fn() -> Value {
	json!({
		"$id": ASSERTION_SCHEMA,
		"oneOf": [
			{
				"additionalProperties": false,
				"properties": {
					"expected": {},
					"id": {"type": "string"},
					"kind": {"const": "equal"},
					"path": {"type": "string"}
				},
				"required": ["kind", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"type": "array"},
					"id": {"type": "string"},
					"kind": {"const": "array-equal"},
					"path": {"type": "string"}
				},
				"required": ["kind", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"type": "array"},
					"id": {"type": "string"},
					"kind": {"const": "multiset-equal"},
					"path": {"type": "string"}
				},
				"required": ["kind", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"minimum": 0, "type": "integer"},
					"id": {"type": "string"},
					"kind": {"const": "count"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"minimum": 0, "type": "integer"},
					"id": {"type": "string"},
					"kind": {"const": "unique"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"allowMissing": {"type": "boolean"},
					"expected": {"minimum": 0, "type": "integer"},
					"id": {"type": "string"},
					"key": {"type": "string"},
					"kind": {"const": "unique-by-key"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path", "key"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"id": {"type": "string"},
					"kind": {"const": "exists"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"id": {"type": "string"},
					"kind": {"const": "absent"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"exclusiveMaximum": {"type": "number"},
					"exclusiveMinimum": {"type": "number"},
					"id": {"type": "string"},
					"kind": {"const": "numeric-bounds"},
					"maximum": {"type": "number"},
					"minimum": {"type": "number"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"id": {"type": "string"},
					"kind": {"const": "predicate"},
					"operand": {},
					"operator": {
						"enum": [
							"equals",
							"not-equals",
							"contains",
							"not-contains",
							"occurs-once",
							"any-contains",
							"none-contains",
							"starts-with",
							"ends-with",
							"in",
							"not-in",
							"greater-than",
							"greater-or-equal",
							"less-than",
							"less-or-equal",
							"type-is",
							"truthy",
							"falsy",
							"has-key",
							"lacks-key"
						]
					},
					"path": {"type": "string"}
				},
				"required": ["kind", "operator"],
				"type": "object"
			}
		],
		"title": "Land typed verification assertion"
	})
}


use serde_json::{Value, json};

use super::Assertion_Schema::Const as ASSERTION_SCHEMA;

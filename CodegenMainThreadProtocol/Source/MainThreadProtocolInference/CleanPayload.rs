//! # CodegenMainThreadProtocol::MainThreadProtocolInference::CleanPayload: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::CleanPayload` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Key: &str,

	Mapping: &ProtocolPolicy::PayloadShape,

	Parameters: &[Value],

	Errors: &mut Vec<String>,
) -> Option<Value> {
	match &Mapping.Kind {
		ProtocolPolicy::PayloadKind::Object(Source) => {
			let mut Fields = Map::new();

			for (Field, Index) in Source.iter() {
				if *Index >= Parameters.len()
					&& !Mapping.AllowOutOfRangeArguments
				{
					Errors.push(format!(
						"PayloadShapes.{Key}: field {Field} references argument {Index}, but upstream has {} parameter(s); fix the mapping or set AllowOutOfRangeArguments with a documented reason",

						Parameters.len()
					));
				}

				Fields.insert((*Field).to_string(), json!(*Index));
			}

			Some(json!({ "Fields": Value::Object(Fields), "Kind": "Object" }))
		},

		ProtocolPolicy::PayloadKind::ChatBuffers(Index) => {
			if *Index >= Parameters.len() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ChatBuffers ArgumentIndex {Index} is outside {} upstream parameter(s)",

					Parameters.len()
				));
			}

			Some(json!({ "ArgumentIndex": *Index, "Kind": "ChatBuffers" }))
		},

		ProtocolPolicy::PayloadKind::ShowTextDocument => {
			if Parameters.is_empty() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ShowTextDocument requires at least one parameter"
				));
			}

			Some(json!({ "Kind": "ShowTextDocument" }))
		},

		ProtocolPolicy::PayloadKind::Positional => {
			Some(json!({ "Kind": "Positional" }))
		},
	}
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

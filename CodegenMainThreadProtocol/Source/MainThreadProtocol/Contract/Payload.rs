//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract::Payload: validate one authored payload mapping
//!
//! ## Contract
//!
//! - `Fn(Key:&str, Mapping:&Policy::PayloadShape, Parameters:&[Value],
//!   Errors:&mut Vec<String>) -> Option<Value>`: validate the object field
//!   indices, chat buffer index and show-text-document parameter requirement
//!   against the upstream parameters and return the JSON payload mapping.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Contract`; the
//!   parent module owns the shared contract.

/// Validate one authored payload mapping against the upstream parameters.
pub fn Fn(
	Key: &str,

	Mapping: &Policy::PayloadShape,

	Parameters: &[Value],

	Errors: &mut Vec<String>,
) -> Option<Value> {
	match &Mapping.Kind {
		Policy::PayloadKind::Object(Source) => {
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

		Policy::PayloadKind::ChatBuffers(Index) => {
			if *Index >= Parameters.len() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ChatBuffers ArgumentIndex {Index} is outside {} upstream parameter(s)",

					Parameters.len()
				));
			}

			Some(json!({ "ArgumentIndex": *Index, "Kind": "ChatBuffers" }))
		},

		Policy::PayloadKind::ShowTextDocument => {
			if Parameters.is_empty() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ShowTextDocument requires at least one parameter"
				));
			}

			Some(json!({ "Kind": "ShowTextDocument" }))
		},

		Policy::PayloadKind::Positional => {
			Some(json!({ "Kind": "Positional" }))
		},
	}
}

use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy;

//! # CodegenMainThreadProtocol::MainThreadProtocolInference::PayloadEquals: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::PayloadEquals` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Authored: &ProtocolPolicy::PayloadShape,

	Derived: &Value,
) -> bool {
	match (
		&Authored.Kind,
		Derived.get("Kind").and_then(Value::as_str).unwrap_or("Positional"),
	) {
		(ProtocolPolicy::PayloadKind::Object(Fields), "Object") => {
			let Some(DerivedFields) =
				Derived.get("Fields").and_then(Value::as_object)
			else {
				return false;
			};

			if Fields.len() != DerivedFields.len() {
				return false;
			}

			Fields.iter().all(|(Field, Index)| {
				DerivedFields.get(*Field).and_then(Value::as_u64)
					== Some(*Index as u64)
			})
		},

		(ProtocolPolicy::PayloadKind::ChatBuffers(Index), "ChatBuffers") => {
			Derived.get("ArgumentIndex").and_then(Value::as_u64)
				== Some(*Index as u64)
		},

		(ProtocolPolicy::PayloadKind::ShowTextDocument, "ShowTextDocument") => {
			true
		},

		(ProtocolPolicy::PayloadKind::Positional, "Positional") => true,

		_ => false,
	}
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

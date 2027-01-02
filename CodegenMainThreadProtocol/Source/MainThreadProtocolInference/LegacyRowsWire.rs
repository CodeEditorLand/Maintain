//! # CodegenMainThreadProtocol::MainThreadProtocolInference::LegacyRowsWire: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::LegacyRowsWire` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Rows: &[ProtocolPolicy::LegacyWireRow],

	MethodKey: &str,
) -> Option<String> {
	for Row in Rows.iter() {
		if Row.Key.ends_with(&format!("/{MethodKey}")) || Row.Key == MethodKey {
			return Some(Row.Wire.to_string());
		}
	}

	None
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

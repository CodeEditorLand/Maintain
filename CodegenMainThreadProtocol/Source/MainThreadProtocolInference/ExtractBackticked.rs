//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ExtractBackticked: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ExtractBackticked` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let Parts: Vec<&str> = Text.split('`').collect();

	for (Position, Part) in Parts.iter().enumerate() {
		if Position % 2 == 1
			&& !Part.is_empty()
			&& !Part.contains(char::is_whitespace)
		{
			Out.push((*Part).to_string());
		}
	}

	Out
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

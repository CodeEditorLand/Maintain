//! # CodegenMainThreadProtocol::MainThreadProtocolInference::RelativeSourcePath: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::RelativeSourcePath` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(File: &str) -> String {
	match File.find("/source/") {
		Some(Position) => File[Position + "/source/".len()..].to_string(),

		None => File.to_string(),
	}
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

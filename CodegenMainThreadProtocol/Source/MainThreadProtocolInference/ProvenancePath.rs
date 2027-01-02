//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ProvenancePath: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ProvenancePath` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Key: &str, Kind: &str) -> String {
	format!("{}#{Kind}.{Key}", ProtocolPolicy::Path)
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

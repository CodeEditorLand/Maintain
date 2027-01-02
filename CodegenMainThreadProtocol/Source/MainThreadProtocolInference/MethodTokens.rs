//! # CodegenMainThreadProtocol::MainThreadProtocolInference::MethodTokens: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::MethodTokens` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Method: &str) -> Vec<String> {
	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	let Normalized = Bare.replace("WebviewView", "View");

	SplitCamel(&Normalized)
}


use super::SplitCamel::Fn as SplitCamel;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

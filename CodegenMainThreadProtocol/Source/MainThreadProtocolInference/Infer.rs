//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Infer: one public inference leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::Infer` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Infer the wire, payload and ambiguity policy and validate authored
/// exceptions against upstream facts and Mountain customers.
///
/// # Errors
///
/// Returns a message when facts/policy are malformed or any authored exception
/// is stale (missing upstream key, legacy row now upstream, wire no Mountain
/// handler accepts, or payload index out of range without an explicit drift
/// flag).
pub fn Fn(
	LandRoot: &Path,

	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Policy: &ProtocolPolicy::MainThreadProtocolPolicy,
) -> Result<Inference, String> {
	let Index = ReadMountain(LandRoot)?;

	InferWithIndex(Facts, Policy, &Index)
}


use super::ReadMountain::Fn as ReadMountain;
use super::InferWithIndex::Fn as InferWithIndex;
use super::Inference::Struct as Inference;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

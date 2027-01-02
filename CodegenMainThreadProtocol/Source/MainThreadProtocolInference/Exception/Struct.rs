//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Exception::Struct: one Exception row
//!
//! ## Contract
//!
//! - `Struct`: the former `Exception` struct, derives, docs and fields verbatim (private fields pub(crate) for sibling leaves).
//!
//! ## Limits
//!
//! - Row data only.

/// One typed authored exception.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Stable key (`Shape/Method` or bare method name).
	pub Key: String,

	/// Kind of exception (`WireOverride`, `LegacyWire`, `PayloadShape`).
	pub Kind: String,

	/// Authored value (wire name or payload kind).
	pub Value: String,

	/// Human reason kept in the policy.
	pub Reason: String,

	/// Policy provenance path.
	pub Provenance: String,
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

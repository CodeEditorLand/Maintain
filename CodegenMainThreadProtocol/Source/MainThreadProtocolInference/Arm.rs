//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Arm: one internal inference row struct
//!
//! ## Contract
//!
//! - `Struct`: preserves the former `MainThreadProtocolInference::Arm` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// One parsed Mountain match arm (top-level handler patterns).
#[derive(Clone, Debug)]
pub(super) struct Struct {
	pub(super) File: String,

	pub(super) Line: usize,

	pub(super) End: usize,

	pub(super) Literals: Vec<String>,
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

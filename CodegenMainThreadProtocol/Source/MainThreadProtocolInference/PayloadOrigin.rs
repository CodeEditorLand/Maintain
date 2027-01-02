//! # CodegenMainThreadProtocol::MainThreadProtocolInference::PayloadOrigin: one closed wire/payload origin vocabulary
//!
//! ## Contract
//!
//! - `Enum`: preserves the former `MainThreadProtocolInference::PayloadOrigin` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Where one payload mapping came from.
#[derive(Clone, Debug, PartialEq)]
pub enum Enum {
	/// Inferred from parameter types or Mountain field readers.
	Derived { Evidence: String },

	/// Authored mapping validated against upstream parameters.
	Authored { Reason: String, Provenance: String },
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

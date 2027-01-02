//! # CodegenMainThreadProtocol::MainThreadProtocolInference::WireOrigin: one closed wire/payload origin vocabulary
//!
//! ## Contract
//!
//! - `Enum`: preserves the former `MainThreadProtocolInference::WireOrigin` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Where one derived or authored wire name came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Derived from upstream facts alone (SCM prefix, ambiguity set, or bare).
	Default,

	/// Inferred from one Mountain customer candidate.
	Mountain { Evidence: Vec<String> },

	/// Authored canonical choice validated against Mountain customers.
	Authored { Reason: String, Provenance: String },
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

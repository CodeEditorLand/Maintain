//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Inference::Struct: one Inference row
//!
//! ## Contract
//!
//! - `Struct`: the former `Inference` struct, derives, docs and fields verbatim (private fields pub(crate) for sibling leaves).
//!
//! ## Limits
//!
//! - Row data only.

/// Complete inference result plus validation findings.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Final wire name for every upstream `Shape/Method` key.
	pub WireByKey: BBTreeMap<String, String>,

	/// Origin of every wire name.
	pub WireOrigins: BBTreeMap<String, WireOrigin>,

	/// Derived minimal ambiguity set (`<Shape>.<bare>` wire rule).
	pub AmbiguousNames: BBTreeSet<String>,

	/// Derived SCM surfaces (`$scm:<bare>` rule).
	pub SCMSurfaces: BBTreeSet<String>,

	/// Payload mapping for every upstream method key that has a derived or
	/// authored mapping; methods absent use `Positional`.
	pub PayloadByKey: BBTreeMap<String, Value>,

	/// Payload mapping keyed by bare method name (legacy aliases included).
	pub PayloadByMethod: BBTreeMap<String, Value>,

	/// Origin for every payload row key.
	pub PayloadOrigins: BBTreeMap<String, PayloadOrigin>,

	/// Legacy payload aliases derived from matching wire names.
	pub LegacyPayloadAliases: BBTreeMap<String, String>,

	/// Typed authored exceptions that remain after inference.
	pub Exceptions: Vec<Exception>,

	/// Stale or invalid authored policy rows (hard errors).
	pub Errors: Vec<String>,

	/// Non-fatal drift/redundancy findings.
	pub Findings: Vec<String>,

	/// Counts for provenance/reporting.
	pub InferredWireCount: usize,

	pub AuthoredWireCount: usize,

	pub InferredPayloadCount: usize,

	pub AuthoredPayloadCount: usize,

	pub LegacyAliasCount: usize,

	pub AuthoredOwnershipCount: usize,
}


use super::super::WireOrigin::Enum as WireOrigin;
use super::super::PayloadOrigin::Enum as PayloadOrigin;
use super::super::Exception::Struct as Exception;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

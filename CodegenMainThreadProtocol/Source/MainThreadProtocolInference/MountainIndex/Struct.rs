//! # CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndex::Struct: one MountainIndex row
//!
//! ## Contract
//!
//! - `Struct`: the former `MountainIndex` struct, derives, docs and fields verbatim (private fields pub(crate) for sibling leaves).
//!
//! ## Limits
//!
//! - Row data only.

/// Index of Mountain customer wire literals, arms, comments and routes.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	pub(crate) Files: BBTreeMap<String, String>,

	pub(crate) Literals: BBTreeMap<String, BBTreeSet<String>>,

	pub(crate) Arms: Vec<Arm>,

	pub(crate) Comments: Vec<Comment>,

	pub(crate) RouteGroups: BBTreeMap<String, BBTreeSet<String>>,

	pub(crate) RouteAliases: BBTreeMap<String, BBTreeSet<String>>,

	pub(crate) FieldReads: BBTreeSet<String>,
}


use super::super::Arm::Struct as Arm;
use super::super::Comment::Struct as Comment;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

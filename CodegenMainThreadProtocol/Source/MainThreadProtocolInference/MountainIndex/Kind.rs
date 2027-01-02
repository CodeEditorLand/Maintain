//! # CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndex::Kind: canonical Container kind for one MountainIndex row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns.
//!
//! ## Limits
//!
//! - Macro output only.

Carrier::Define_Container_Kind!(
	Kind,
	"CodegenMainThreadProtocolMountainIndex",
	super::Struct::Struct,
	Columns = [
		"Files",
		"Literals",
		"Arms",
		"Comments",
		"RouteGroups",
		"RouteAliases",
		"FieldReads"
	]
);

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

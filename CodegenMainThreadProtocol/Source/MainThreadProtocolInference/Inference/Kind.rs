//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Inference::Kind: canonical Container kind for one Inference row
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
	"CodegenMainThreadProtocolInference",
	super::Struct::Struct,
	Columns = [
		"WireByKey",
		"WireOrigins",
		"AmbiguousNames",
		"SCMSurfaces",
		"PayloadByKey",
		"PayloadByMethod",
		"PayloadOrigins",
		"LegacyPayloadAliases",
		"Exceptions",
		"Errors",
		"Findings",
		"InferredWireCount",
		"AuthoredWireCount",
		"InferredPayloadCount",
		"AuthoredPayloadCount",
		"LegacyAliasCount",
		"AuthoredOwnershipCount"
	]
);

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

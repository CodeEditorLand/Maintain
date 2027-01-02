//! # CodegenMainThreadProtocol::MainThreadProtocolInference::IsHandler: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::IsHandler` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(File: &str) -> bool {
	File.contains("/track/effect/createeffectforrequest/")
		|| File.contains("/rpc/cocoon/cocoonservice/protocol/genericrequest/")
		|| File
			.contains("/rpc/cocoon/cocoonservice/protocol/genericnotification/")
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

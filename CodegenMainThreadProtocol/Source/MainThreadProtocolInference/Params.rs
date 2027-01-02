//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Params: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::Params` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Fact: &Method_Fact) -> Vec<Value> {
	Fact.Params
		.iter()
		.map(|Param| {
			json!({
				"name": Param.Name,
				"optional": Param.Optional,
				"rest": Param.Rest,
				"type": Param.Type,
			})
		})
		.collect()
}


use super::Method_Fact::Type as Method_Fact;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

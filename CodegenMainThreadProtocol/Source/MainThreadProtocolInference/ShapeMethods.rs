//! # CodegenMainThreadProtocol::MainThreadProtocolInference::ShapeMethods: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::ShapeMethods` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Upstream: &BBTreeMap<String, (String, String, Method_Fact)>,
) -> BBTreeMap<String, BBTreeSet<String>> {
	let mut Out: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for (Shape, Method, _) in Upstream.values() {
		Out.entry(Shape.clone())
			.or_default()
			.insert(Method.strip_prefix('$').unwrap_or(Method).to_string());
	}

	Out
}


use super::Method_Fact::Type as Method_Fact;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

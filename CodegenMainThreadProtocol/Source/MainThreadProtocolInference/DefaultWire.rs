//! # CodegenMainThreadProtocol::MainThreadProtocolInference::DefaultWire: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::DefaultWire` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Shape: &str,

	Method: &str,

	Ambiguous: &BBTreeSet<String>,

	SCMSurfaces: &BBTreeSet<String>,
) -> String {
	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	if SCMSurfaces.contains(Shape) && Method.starts_with('$') {
		return format!("$scm:{Bare}");
	}

	if Ambiguous.contains(Bare) {
		return format!("{Shape}.{Bare}");
	}

	Bare.to_string()
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

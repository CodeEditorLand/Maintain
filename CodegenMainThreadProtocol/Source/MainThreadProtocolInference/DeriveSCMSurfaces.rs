//! # CodegenMainThreadProtocol::MainThreadProtocolInference::DeriveSCMSurfaces: one public inference leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::DeriveSCMSurfaces` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Read the SCM surface selection from policy. The selection stays authored
/// because `$scm:<bare>` is the shared relay wire convention for the SCM and
/// QuickDiff surfaces (Cocoon's `RelayMethod` fallback emits it and Wind's
/// `ChannelRouteMap` routes the `$scm:` prefix), so every `$` method of a
/// listed shape is relayed as `$scm:<bare>` regardless of which Mountain
/// handler currently names that wire.
pub fn Fn(
	Policy: &ProtocolPolicy::MainThreadProtocolPolicy,
) -> BBTreeSet<String> {
	Policy
		.WireDerivation
		.SCMSurfaces
		.iter()
		.map(|Each| (*Each).to_string())
		.collect()
}


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

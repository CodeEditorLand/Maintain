//! # CodegenMainThreadProtocol::MainThreadProtocolInference::TokensMatch: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::TokensMatch` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Method: &str, Wire: &str) -> bool {
	let MethodParts = MethodTokens(Method);

	let WireParts = WireTokens(Wire);

	if WireParts.is_empty() || WireParts.len() > MethodParts.len() {
		return false;
	}

	for Start in 0..=MethodParts.len() - WireParts.len() {
		if MethodParts[Start..Start + WireParts.len()] == WireParts[..] {
			return true;
		}
	}

	false
}


use super::MethodTokens::Fn as MethodTokens;
use super::WireTokens::Fn as WireTokens;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

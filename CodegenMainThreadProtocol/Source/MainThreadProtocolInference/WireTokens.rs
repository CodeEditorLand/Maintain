//! # CodegenMainThreadProtocol::MainThreadProtocolInference::WireTokens: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::WireTokens` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(Wire: &str) -> Vec<String> {
	let Bare = Wire.strip_prefix('$').unwrap_or(Wire);

	let WithoutPrefix = match Bare.find(':') {
		Some(Position) => &Bare[Position + 1..],

		None => Bare,
	};

	SplitCamel(
		WithoutPrefix
			.rsplit(|Each| Each == '.' || Each == ':')
			.next()
			.unwrap_or(WithoutPrefix),
	)
}


use super::SplitCamel::Fn as SplitCamel;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

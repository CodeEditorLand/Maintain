//! # CodegenMainThreadProtocol::MainThreadProtocolInference::SourceDomain: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::SourceDomain` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(File: &str) -> String {
	let Relative = RelativeSourcePath(File);

	if let Some(Position) = Relative.find("/createeffectforrequest/") {
		return (&Relative[Position + "/createeffectforrequest/".len()..])
			.split('/')
			.next()
			.unwrap_or("")
			.to_string();
	}

	if Relative.contains("/genericnotification/") {
		return "genericnotification".to_string();
	}

	if Relative.contains("/genericrequest/") {
		return "genericrequest".to_string();
	}

	Relative.split('/').next().unwrap_or("").to_string()
}


use super::RelativeSourcePath::Fn as RelativeSourcePath;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

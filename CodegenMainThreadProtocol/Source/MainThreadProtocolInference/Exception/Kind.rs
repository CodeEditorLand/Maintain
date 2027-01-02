//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Exception::Kind: canonical Container kind for one Exception row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only.

Carrier::Define_Container_Kind!(
	Kind,
	"CodegenMainThreadProtocolException",
	super::Struct::Struct,
	Columns = ["Key", "Kind", "Value", "Reason", "Provenance"],
	Validate = super::Validate::Fn
);

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

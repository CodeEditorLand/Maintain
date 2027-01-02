//! # CodegenMainThreadProtocol::MainThreadProtocolInference::FactsPath: one authored inference constant
//!
//! ## Contract
//!
//! - `Const`: preserves the former `MainThreadProtocolInference::FactsPath` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Rest protocol facts label relative to the Land root.
pub const Const: &str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Method_Fact: the typed protocol method fact alias
//!
//! ## Contract
//!
//! - `Type`: preserves the former `MainThreadProtocolInference::Method_Fact` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// One typed protocol method fact row.
pub type Type = Store::Upstream::VSCodeProtocolMethod::Type;


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

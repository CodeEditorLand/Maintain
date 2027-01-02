//! # CodegenMainThreadProtocol::MainThreadProtocolInference::MountainSource: one authored inference constant
//!
//! ## Contract
//!
//! - `Const`: preserves the former `MainThreadProtocolInference::MountainSource` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Default Mountain source root relative to the Land root.
pub const Const: &str = "Element/Mountain/Configuration/Source";


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

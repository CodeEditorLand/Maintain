//! # CodegenMainThreadProtocol::MainThreadProtocolInference::PolicyPath: one authored inference constant
//!
//! ## Contract
//!
//! - `Const`: preserves the former `MainThreadProtocolInference::PolicyPath` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

/// Typed authored protocol policy owner path relative to the Land root.
pub const Const: &str = crate::MainThreadProtocol::Policy::Path;


use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

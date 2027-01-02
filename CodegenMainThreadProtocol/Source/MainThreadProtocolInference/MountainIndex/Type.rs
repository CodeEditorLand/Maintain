//! # CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndex::Type: canonical Container row type
//!
//! ## Contract
//!
//! - `Type`: `Carrier::Row` of the `MountainIndex` Container kind.
//!
//! ## Limits
//!
//! - Alias only.

/// Canonical Container row for one MountainIndex.
pub type Type = Carrier::Row<Kind>;


use super::Kind::Kind;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

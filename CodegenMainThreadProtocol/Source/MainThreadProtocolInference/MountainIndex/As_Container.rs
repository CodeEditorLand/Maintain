//! # CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndex::As_Container: wrap one MountainIndex row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl MountainIndex` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of the `MountainIndex` row module.

impl super::Struct::Struct {
	/// Wraps this MountainIndex row as one canonical Container row.
	pub fn As_Container(&self) -> MountainIndexContainer {
		MountainIndexContainer::From_Body(
			String::from("CodegenMainThreadProtocolMountainIndex"),
			self.clone(),
		)
	}
}


use super::Type::Type as MountainIndexContainer;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

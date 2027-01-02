//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Inference::As_Container: wrap one Inference row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Inference` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of the `Inference` row module.

impl super::Struct::Struct {
	/// Wraps this Inference row as one canonical Container row.
	pub fn As_Container(&self) -> InferenceContainer {
		InferenceContainer::From_Body(
			format!(
				"CodegenMainThreadProtocolInference:{}",
				self.InferredWireCount
			),
			self.clone(),
		)
	}
}


use super::Type::Type as InferenceContainer;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Exception::As_Container: wrap one Exception row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Exception` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of the `Exception` row module.

impl super::Struct::Struct {
	/// Wraps this Exception row as one canonical Container row.
	pub fn As_Container(&self) -> ExceptionContainer {
		ExceptionContainer::From_Body(
			format!("CodegenMainThreadProtocolException:{}", self.Key),
			self.clone(),
		)
	}
}


use super::Type::Type as ExceptionContainer;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

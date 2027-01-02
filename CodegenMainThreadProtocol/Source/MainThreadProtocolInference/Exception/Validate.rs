//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Exception::Validate: validate one Exception row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Exception` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Exception`.

/// Validates one Exception row: Key is required.
pub fn Fn(Body: &Exception) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenMainThreadProtocolException: Key is required",
		));
	}

	Ok(())
}


use super::Struct::Struct as Exception;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;

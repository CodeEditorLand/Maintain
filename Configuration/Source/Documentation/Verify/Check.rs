//! # Documentation::Verify::Check: One tree: current renderer, and the policy in force.
//!
//! ## Contract
//!
//! - `Fn`: One tree: current renderer, and the policy in force.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Verify`; the parent module owns the shared
//!   contract.

/// One tree: current renderer, and the policy in force.
pub fn Fn(
	Target:&Scope::Struct,
	Active:&str,
	Wanted:&str,
) -> Result<(), String> {
	let Doc = Target.Directory.join(Tree::Path).join("doc");

	let Index = Doc.join("index.html");

	let Page = match std::fs::read_to_string(&Index) {
		Ok(Page) => Page,

		Err(Cause) => return Err(format!("index.html: {}", Cause)),
	};

	match Page.contains(Active) {
		true => {},

		false => return Err("built by another rustdoc".to_string()),
	}

	match std::fs::read_to_string(Doc.join("_headers")) {
		Ok(Written) if Written == Wanted => Ok(()),

		Ok(_) => Err("_headers: not the current policy".to_string()),

		Err(Cause) => Err(format!("_headers: {}", Cause)),
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Documentation::{Policy, Scope, Tree},
};
use ::Runtime::Report;

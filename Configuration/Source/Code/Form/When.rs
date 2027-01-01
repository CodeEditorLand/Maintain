//! # Code::Form::When: resolve `when("flag")` to its rail state
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: our own syntax
//!   `when("flag")` - resolve a rail flag to its capability, rail and
//!   subscription.
//!
//! ## Limits
//!
//! - One leaf of `Code::Form`; the parent module owns the shared contract.

/// Our own syntax: `when("flag")` - resolve a rail flag to its capability, rail
/// and subscription.
pub(crate) fn Fn(Store: &Path, Rest: &str) -> Result<(), String> {
	let Raw = Rest.trim();

	let Flag = Raw
		.trim_start_matches("when")
		.trim()
		.trim_start_matches('(')
		.trim_end_matches(')')
		.trim()
		.trim_matches('"')
		.trim_matches('\'')
		.to_string();

	if Flag.is_empty() {
		println!("usage: when <flag>  (or when(\"flag\"))");

		return Ok(());
	}

	super::Resolve_Flag::Fn(Store, &Flag)
}

use std::path::Path;

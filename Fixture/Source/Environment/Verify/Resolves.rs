//! # Fixture::Environment::Verify::Resolves: Whether a row's module exists under `Root` and a recorded line is in range.
//!
//! ## Contract
//!
//! - `Fn`: Whether a row's module exists under `Root` and a recorded line is in
//!   range.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Verify`; the parent module owns the
//!   shared contract.

/// Whether a row's module exists under `Root` and a recorded line is in range.
pub fn Fn(Root: &Path, Module: &str, Line: Option<u32>) -> bool {
	if Module.is_empty() {
		return false;
	}

	let Ok(Text) = std::fs::read_to_string(Root.join(Module)) else {
		return false;
	};

	match Line {
		Some(Value) => Value >= 1 && (Value as usize) <= Text.lines().count(),

		None => true,
	}
}

use std::path::Path;

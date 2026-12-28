//! # Format::Rule::Blank::TypeScript::Owned: Whether the blank-line rule applies to `At`.
//!
//! ## Contract
//!
//! - `Fn`: Whether the blank-line rule applies to `At`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::TypeScript`; the parent module owns the
//!   shared contract.

/// Whether the blank-line rule applies to `At`.
pub fn Fn(At:&Path) -> bool {

	match (At).extension().and_then(|Each| Each.to_str()) {
		Some("ts") | Some("tsx") | Some("js") | Some("jsx") => true,

		_ => false,
	}
}

use std::{
	fs,
	path::{Component, Path},
};

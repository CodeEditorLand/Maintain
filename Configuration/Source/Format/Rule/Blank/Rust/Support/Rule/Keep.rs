//! # Format::Rule::Blank::Rust::Keep: Whether the pass may rewrite `At`.
//!
//! ## Contract
//!
//! - `Fn`: Whether the pass may rewrite `At`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

/// Whether the pass may rewrite `At`.
pub fn Fn(At:&Path) -> bool {

	for Each in At.components() {
		match Each {
			Component::Normal(Name) => {
				if crate::Runtime::Walk::Skip::Directory::Fn(
					&Name.to_string_lossy(),
				) {
					return false;
				}
			},

			_ => {},
		}
	}

	true
}

use std::{
	fs,
	path::{Component, Path},
};

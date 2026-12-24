//! # Format::Rule::Blank::TypeScript::Keep: Whether the pass may rewrite `At`.
//!
//! ## Contract
//!
//! - `Fn`: Whether the pass may rewrite `At`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::TypeScript`; the parent module owns the shared contract.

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

	let Stem = M!(Take_Some_Or(
		At.file_stem().and_then(|Each| Each.to_str()),
		Stem,
		return false
	));

	if crate::Runtime::Walk::Skip::GeneratedStem::Fn(&Stem) {
		return false;
	}

	true
}

use std::{
	fs,
	path::{Component, Path},
};

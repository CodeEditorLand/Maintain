//! # Repository::Hooks::Vendored: whether a path is upstream's tree
//!
//! ## What this is
//!
//! The test that decides whether a work tree sits inside
//! `Dependency/<Vendor>/Dependency`, the vendored fork.
//!
//! ## Why it exists
//!
//! A vendored fork is upstream's tree, not ours: its hooks are neither
//! pointed at nor marked executable, because changing them would diverge
//! from the source the fork mirrors. The path shape is the only fact needed.
//!
//! ## What it refuses
//!
//! - A single `Dependency` component: only the second one marks a vendored
//!   tree, so a repository named `Dependency` at the root is not mistaken
//!   for one.
//!
//! Implementation detail: `Fn` is the only function here.

use std::path::{Component, Path};

/// Whether `At` is inside `Dependency/<Vendor>/Dependency`, the vendored fork.
pub fn Fn(At:&Path) -> bool {
	let mut Seen = 0usize;

	for Each in At.components() {
		match Each {
			Component::Normal(Name) => {
				match Name.to_string_lossy().as_ref() {
					"Dependency" => {
						Seen += 1;

						if Seen == 2 {
							return true;
						}
					},

					_ => {},
				}
			},

			_ => {},
		}
	}

	false
}

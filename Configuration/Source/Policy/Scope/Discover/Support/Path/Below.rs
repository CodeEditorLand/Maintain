//! # Policy::Scope::Discover::Below: A relative path with forward slashes, as the policy spells one.
//!
//! ## Contract
//!
//! - `Fn`: A relative path with forward slashes, as the policy spells one.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// A relative path with forward slashes, as the policy spells one.
pub fn Fn(Relative: &Path) -> String {
	let mut Parts: Vec<String> = Vec::new();

	for Each in Relative.components() {
		match Each {
			Component::Normal(Name) => {
				Parts.push(Name.to_string_lossy().into_owned())
			},

			_ => {},
		}
	}

	Parts.join("/")
}

use std::path::{Component, Path};

//! # Repository::Upkeep::Health::Hook::Vendored: whether a path is upstream's tree
//!
//! ## Contract
//!
//! - `Fn(At: &Path) -> bool`: return true when `At` has at least two normal
//!   components named `Dependency`.
//! - `MUST` ignore non-normal components (mechanism: `match` on `Component`).
//!
//! ## Limits
//!
//! - Does not check that `At` exists or that the middle component is a vendor
//!   name; any second `Dependency` component matches.

/// Whether `At` contains two `Dependency` components, the vendored fork shape.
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

use std::path::{Component, Path};

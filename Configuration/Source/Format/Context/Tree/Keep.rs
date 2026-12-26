//! # Format::Context::Tree::Keep: Whether the walk may enter and record `At`.
//!
//! ## Contract
//!
//! - `Fn`: Whether the walk may enter and record `At`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Tree`; the parent module owns the shared
//!   contract.

/// Whether the walk may enter and record `At`.
pub fn Fn(Base:&Path, At:&Path) -> bool {

	let Rest = M!(Take_Ok_Or(At.strip_prefix(Base), Rest, _, return true));

	let Parts:Vec<String> = Rest
		.components()
		.filter_map(|Each| {
			match Each {
				Component::Normal(Name) => {
					Some(Name.to_string_lossy().into_owned())
				},

				_ => None,
			}
		})
		.collect();

	if crate::Format::Context::Tree::Prune::Const.contains(
		&(match Parts.last() {
			Some(Last) => Last.as_str(),

			None => return true,
		}),
	) {
		return false;
	}

	if crate::Format::Context::Tree::Suffixed::Fn(&Parts) {
		return false;
	}

	!crate::Format::Context::Tree::Vendored::Fn(&Parts)
}

use std::path::{Component, Path};

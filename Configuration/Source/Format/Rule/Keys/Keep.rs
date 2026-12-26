//! # Format::Rule::Keys::Keep: Whether a path is outside every excluded directory.
//!
//! ## Contract
//!
//! - `Fn`: Whether a path is outside every excluded directory.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared
//!   contract.

/// Whether a path is outside every excluded directory.
pub fn Fn(At:&Path) -> bool {

	At.components().all(|Each| {
		match Each {
			std::path::Component::Normal(Name) => {
				match Name.to_str() {
					Some(Name) => {
						!crate::Format::Rule::Keys::Exclude::Const
							.contains(&Name)
					},

					None => true,
				}
			},

			_ => true,
		}
	})
}

use std::{fs, path::Path};

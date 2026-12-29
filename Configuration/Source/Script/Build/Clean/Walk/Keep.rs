//! # Script::Build::Clean::Walk::Keep: Whether the walk may enter one path.

/// Whether the walk may enter one path.
pub(crate) fn Fn(At:&Path, LandRoot:&Path) -> bool {
	let Rest = Compositional::Recover! {
		Result: At.strip_prefix(LandRoot),

		Miss: return true,
	};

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

	!Parts.iter().any(|Each| {
		matches!(
			Each.as_str(),
			"node_modules"
				| "Target"
				| "target"
				| "Documentation"
				| "Dependency"
		)
	})
}

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

//! # Documentation::Render::Location: one tree's root-relative doc directory
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target) -> String`: the forward-slashed path of the tree's
//!   `doc` directory relative to `LandRoot`, used as the declared output row
//!   for the shared stage cache.
//!
//! ## Limits
//!
//! - Derives the Element path from the resolved target directory and falls back
//!   to the target name when the directory is outside the root.

/// One tree's root-relative doc directory.
pub fn Fn(LandRoot: &Path, Target: &DocumentationScope) -> String {
	let Relative = match Target.Directory.strip_prefix(LandRoot) {
		Ok(Relative) => Relative.to_path_buf(),

		Err(_) => {
			match Target.Name.as_str() {
				crate::Documentation::Render::Aggregate::Const => {
					PathBuf::new()
				},

				_ => PathBuf::from("Element").join(&Target.Name),
			}
		},
	};

	let Doc = Relative.join(::DocumentationCore::Tree::Path).join("doc");

	let Parts: Vec<String> = Doc
		.components()
		.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
		.collect();

	Parts.join("/")
}

use std::path::{Path, PathBuf};

use ::DocumentationCore::Scope::DocumentationScope;

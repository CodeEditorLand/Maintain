//! # Gate::Generation::Check::Generation_Path_Spelling_Ok: Whether `Path` spells its `Configuration/` subtree through the
//!
//! ## Contract
//!
//! - `Fn`: Whether `Path` spells its `Configuration/` subtree through the
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// Whether `Path` spells its `Configuration/` subtree through the
/// `Common::Surface::Path` roots.
pub fn Fn(Path:&str) -> bool {

	let Roots = [
		Common::Surface::Path::Roots::SourceRoot::Const,

		Common::Surface::Path::Roots::GeneratedRoot::Const,

		Common::Surface::Path::Roots::WaterGeneratedRoot::Const,

		Common::Surface::Path::Roots::WaterOverrideRoot::Const,

		Common::Surface::Path::Roots::RestGeneratedRoot::Const,
	];

	let Some(At) = Path.find("Configuration/") else {
		return true;
	};

	let Tail = &Path[At..];

	Roots.iter().any(|Root| {
		Tail == *Root
			|| Tail
				.strip_prefix(*Root)
				.map(|Rest| Rest.starts_with('/'))
				.unwrap_or(false)
	})
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

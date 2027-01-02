//! # Gate::Generation::Check::Generation_Path_Spelling_Ok: whether `Path` spells its `Configuration/` subtree through the `Common::Surface::Path` roots
//!
//! ## Contract
//!
//! - `Fn`: whether `Path` spells its `Configuration/` subtree through the
//!   `Common::Surface::Path` roots.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Check`; the parent module owns the shared
//!   contract.

/// Whether `Path` spells its `Configuration/` subtree through the
/// `Common::Surface::Path` roots.
pub fn Fn(Path: &str) -> bool {
	let Roots = [
		Common::Surface::Path::Roots::SourceRoot::Const,
		Common::Surface::Path::Roots::GeneratedRoot::Const,
		Common::Surface::Path::Roots::SurfaceGeneratedRoot::Const,
		Common::Surface::Path::Roots::SurfaceOverrideRoot::Const,
		Common::Surface::Path::Roots::RestGeneratedRoot::Const,
	];

	let At = if Path.starts_with("Configuration/") {
		0usize
	} else if let Some(Index) = Path.find("/Configuration/") {
		Index + 1
	} else {
		return true;
	};

	let Prefix = Path[..At].trim_end_matches('/');

	let Element_Scoped = At == 0
		|| (Prefix.starts_with("Element/") && !Prefix[8..].contains('/'));

	if !Element_Scoped {
		return true;
	}

	let Tail = &Path[At..];

	Roots.iter().any(|Root| {
		Tail == *Root
			|| Tail
				.strip_prefix(*Root)
				.map(|Rest| Rest.starts_with('/'))
				.unwrap_or(false)
	})
}

use std::path::Path;

//! # Repository::Upkeep::Settings::License::Prune: whether a directory is one the walk never enters

/// Whether a directory is one the walk never enters.
///
/// A nested repository is pruned too: `Repository::Read::Walk::Tree` visits it
/// as its own target, so descending into it here would report the same file
/// twice.
pub(crate) fn Fn(At:&Path, Root:&Path) -> bool {

	if matches!(
		At.file_name().and_then(|Each| Each.to_str()).unwrap_or(""),

		"node_modules"
			| ".git"
			| "Target"
			| "target"
			| "dist"
			| "build"
			| "Documentation"
			| "debug"
	) {
		return true;
	}

	At != Root && At.join(".git").exists()
}

use std::path::Path;

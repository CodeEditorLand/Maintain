//! # Provenance::Digest::Tree::Directory: digest one directory tree

/// Digest one directory tree.
pub fn Fn(Dir: &Path) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::Directory(Dir)
}

use std::path::Path;

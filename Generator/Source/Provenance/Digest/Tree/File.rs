//! # Provenance::Digest::Tree::File: SHA-256 and byte length of one file

/// SHA-256 and byte length of one file.
pub fn Fn(Path: &Path) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::File(Path)
}

use std::path::Path;

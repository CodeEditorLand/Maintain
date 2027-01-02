//! # Provenance::Digest::Tree::Glob: digest the files matched by one root-relative glob pattern

/// Digest the files matched by one root-relative glob pattern.
pub fn Fn(Root: &Path, Pattern: &str) -> Result<(String, u64), String> {
	Hosted::Digest::Tree::Glob(Root, Pattern)
}

use std::path::Path;

//! # Test::StageCache::Support::Manual::Repo_Root: Return the Land repository root from the Maintain manifest directory.

/// Return the Land repository root from the Maintain manifest directory.
pub(crate) fn Fn() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::path::{Path, PathBuf};

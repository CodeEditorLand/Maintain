//! # Test::StageCache::Support::Manual::Repo_Root: Return the Land repository root from the Maintain manifest directory.

/// Return the Land repository root from the Maintain manifest directory through
/// the shared `TestSupport::Workspace::Root` owner.
pub(crate) fn Fn() -> PathBuf {
	TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
}

use std::path::PathBuf;

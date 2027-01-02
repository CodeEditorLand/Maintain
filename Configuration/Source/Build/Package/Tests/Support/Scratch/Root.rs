//! # Build::Package::Tests::Support::Scratch::Root: resolve the Land repository root from the crate manifest directory

/// Resolve the Land repository root from the crate manifest directory through
/// the shared `TestSupport::Workspace::Root` owner.
pub(crate) fn Fn() -> PathBuf {
	TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
}

use std::path::PathBuf;

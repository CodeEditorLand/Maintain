//! # Test::Reverse::Support::Root: The repository root (the Maintain package is `Element/Maintain`).

/// The repository root (the Maintain package is `Element/Maintain`).
pub(crate) fn Fn() -> PathBuf {
	TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
}

use std::path::PathBuf;

use DeriveReverse::Reverse;

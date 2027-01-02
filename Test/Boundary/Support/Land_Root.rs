//! # Test::Boundary::Support::Land_Root: The Land workspace root above this Maintain crate.

/// The Land workspace root above this Maintain crate.
pub(crate) fn Fn() -> PathBuf {
	TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
}

use std::path::PathBuf;

use ::Boundary;

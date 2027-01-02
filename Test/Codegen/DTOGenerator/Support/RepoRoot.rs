//! # Test::Codegen::DTOGenerator::Support::RepoRoot: The repository root, two levels above `Element/Maintain`.

/// The repository root, two levels above `Element/Maintain`.
pub(crate) fn Fn() -> PathBuf {
	TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
}

use std::path::PathBuf;

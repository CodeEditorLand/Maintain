//! # Test::Codegen::DTOGenerator::Support::RepoRoot: The repository root, two levels above `Element/Maintain`.

use std::path::PathBuf;

use LibraryMaintain::{Codegen, Derive};

/// The repository root, two levels above `Element/Maintain`.
pub(crate) fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

//! # Test::Boundary::Support::Land_Root: The Land workspace root above this Maintain crate.

/// The Land workspace root above this Maintain crate.
pub(crate) fn Fn() -> PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.and_then(Path::parent)
		.expect("Maintain lives under Land/Element")
		.to_path_buf()
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;

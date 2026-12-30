//! # Test::Boundary::Support::Temp_Root: A unique temporary Land root for one synthetic Element test.

/// A unique temporary Land root for one synthetic Element test.
pub(crate) fn Fn(Tag:&str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("Maintain-Boundary", Tag)
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;

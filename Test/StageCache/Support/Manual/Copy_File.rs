//! # Test::StageCache::Support::Manual::Copy_File: Copy one fixture file between paths.

/// Copy one fixture file between paths through the shared
/// `TestSupport::SourceTree::Copy` owner.
pub(crate) fn Fn(From: &Path, To: &Path) {
	TestSupport::SourceTree::Copy::Fn(From, To);
}

use std::path::Path;

//! # Test::StageCache::Support::Manual::Copy_Directory: Recursively copy one fixture directory.

/// Recursively copy one fixture directory through the shared
/// `TestSupport::SourceTree::Copy_Directory` owner.
pub(crate) fn Fn(From: &Path, To: &Path) {
	TestSupport::SourceTree::Copy_Directory::Fn(From, To);
}

use std::path::Path;

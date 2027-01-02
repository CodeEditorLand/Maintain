//! # Test::StageCache::Support::Manual::Copy_File: Copy one fixture file between paths.

/// Copy one fixture file between paths.
pub(crate) fn Fn(From: &Path, To: &Path) {
	if let Some(Parent) = To.parent() {
		std::fs::create_dir_all(Parent).expect("create copy directory");
	}

	std::fs::copy(From, To).unwrap_or_else(|Why| {
		panic!("copy {} -> {}: {Why}", From.display(), To.display())
	});
}

use std::path::Path;

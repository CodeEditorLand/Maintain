//! # Test::StageCache::Support::Common::Modified: Return the modified timestamp of one fixture path.

/// Return the modified timestamp of one fixture path.
pub(crate) fn Fn(At: &Path) -> std::time::SystemTime {
	std::fs::metadata(At)
		.and_then(|Each| Each.modified())
		.expect("file metadata")
}

use std::path::Path;

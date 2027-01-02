//! # Build::Package::Tests::Support::Symlink::Create_Symlink_File: create a file symlink on the current platform

/// Create a file symlink on the current platform.
pub(crate) fn Fn(From: &Path, To: &Path) -> bool {
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink(From, To).is_ok()
	}

	#[cfg(windows)]
	{
		std::os::windows::fs::symlink_file(From, To).is_ok()
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = (From, To);

		false
	}
}

use std::path::Path;

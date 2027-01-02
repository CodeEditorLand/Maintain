//! # Build::Package::Tests::Support::Symlink::Create_Symlink_Dir: create a directory symlink on the current platform

/// Create a directory symlink on the current platform.
pub(crate) fn Fn(From: &Path, To: &Path) -> bool {
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink(From, To).is_ok()
	}

	#[cfg(windows)]
	{
		std::os::windows::fs::symlink_dir(From, To).is_ok()
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = (From, To);

		false
	}
}

use std::path::Path;

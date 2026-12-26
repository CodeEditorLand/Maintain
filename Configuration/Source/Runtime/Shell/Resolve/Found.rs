//! # Runtime::Shell::Resolve::Found: the resolved shell path, when one is found beyond the bare name

/// The resolved shell path, when one is found beyond the bare name.
pub(super) fn Fn() -> Option<PathBuf> {

	#[cfg(windows)]
	{
		if let Some(Path) = crate::Runtime::Command::Resolve::Path::Fn("sh") {
			return Some(Path);
		}

		for Each in super::Git_Locations::Fn() {
			if Each.is_file() {
				return Some(Each);
			}
		}

		None
	}

	#[cfg(not(windows))]
	{
		None
	}
}

use std::path::PathBuf;

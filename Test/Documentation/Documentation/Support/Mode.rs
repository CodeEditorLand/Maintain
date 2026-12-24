//! # Test::Documentation::Documentation::Support::Mode: Set one file's mode, so a write that should not happen would fail.

/// Set one file's mode, so a write that should not happen would fail.
pub(crate) fn Fn(File:&Path, Bits:u32) {
	let mut Permissions = fs::metadata(File).expect("metadata").permissions();

	#[cfg(unix)]
	{
		Permissions.set_mode(Bits);

		use std::os::unix::fs::PermissionsExt;
	}

	#[cfg(not(unix))]
	{
		Permissions.set_readonly(Bits & 0o222 == 0);
	}

	fs::set_permissions(File, Permissions).expect("permissions");
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMaintain::Documentation::{Header, Scope, Tree, Verify};

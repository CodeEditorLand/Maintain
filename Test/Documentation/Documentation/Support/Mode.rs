//! # Test::Documentation::Documentation::Support::Mode: Set one file's mode, so a write that should not happen would fail.

/// Set one file's mode, so a write that should not happen would fail.
pub(crate) fn Fn(File:&Path, Bits:u32) {
	let mut Permissions = fs::metadata(File).expect("metadata").permissions();

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		Permissions.set_mode(Bits);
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

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Verify};

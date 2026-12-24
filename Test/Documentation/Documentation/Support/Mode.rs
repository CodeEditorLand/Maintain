//! # Test::Documentation::Documentation::Support::Mode: Set one file's mode, so a write that should not happen would fail.

use std::{
	fs,
	os::unix::fs::PermissionsExt,
	path::{Path, PathBuf},
};

use Maintain::Documentation::{Header, Scope, Tree, Verify};

/// Set one file's mode, so a write that should not happen would fail.
pub(crate) fn Fn(File:&Path, Bits:u32) {
	let mut Permissions = fs::metadata(File).expect("metadata").permissions();

	Permissions.set_mode(Bits);

	fs::set_permissions(File, Permissions).expect("permissions");
}

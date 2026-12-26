//! # Repository::Upkeep::Health::Hook::Mark: make every tracked hook executable
//!
//! ## Contract
//!
//! - `Fn(Folder: &Path) -> usize`: add the executable bits to every regular
//!   file in `Folder` that lacks any, and return how many files changed.
//! - `MUST` only add mode bits (`0o111`); `MUST NOT` clear existing bits.
//! - Returns `0` when `Folder` cannot be read, on a non-Unix target, or when no
//!   file changed (mechanism: `Result`/`#[cfg]`).
//!
//! ## Limits
//!
//! - Does not recurse into subdirectories and ignores non-regular files.
//! - Does not verify that a changed file is a hook script.

/// Mark every regular file in `Folder` executable and return how many changed.
pub fn Fn(Folder:&Path) -> usize {

	#[cfg(unix)]
	{
		let Ok(Entries) = std::fs::read_dir(Folder) else {
			return 0;
		};

		let mut Count = 0;

		for Each in Entries.flatten() {
			let Ok(Meta) = Each.metadata() else {
				continue;
			};

			if !Meta.is_file() {
				continue;
			}

			let Mode = Meta.permissions().mode();

			if Mode & 0o111 != 0 {
				continue;
			}

			let mut Permissions = Meta.permissions();

			Permissions.set_mode(Mode | 0o111);

			if std::fs::set_permissions(Each.path(), Permissions).is_ok() {
				Count += 1;
			}
		}

		use std::os::unix::fs::PermissionsExt;

		Count
	}

	#[cfg(not(unix))]
	{
		let _ = Folder;

		0
	}
}

use std::path::Path;

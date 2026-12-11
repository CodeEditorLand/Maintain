//! # Repository::Hooks::Mark: make every tracked hook executable
//!
//! ## What this is
//!
//! The mode-bit repair of a `.githooks` directory: every regular file that
//! lacks an executable bit gets one, and the count of changed files is
//! returned.
//!
//! ## Why it exists
//!
//! A clone can lose the executable bit, and a hook that is not executable
//! silently never runs. The repair is local to the folder `Hooks` already
//! points at, so it belongs beside the key that points there.
//!
//! ## What it refuses
//!
//! - A directory that cannot be read: `0`, because there is nothing to
//!   report.
//! - A non-Unix target: `0`, because the executable bit is a Unix concept.
//! - A subdirectory or a failed `set_permissions`: skipped, because only
//!   regular files are hooks.
//!
//! Implementation detail: `Fn` is the only function here.

use std::path::Path;

/// Mark every file in `Folder` executable and report how many changed.
pub fn Fn(Folder:&Path) -> usize {
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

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

		Count
	}

	#[cfg(not(unix))]
	{
		let _ = Folder;

		0
	}
}

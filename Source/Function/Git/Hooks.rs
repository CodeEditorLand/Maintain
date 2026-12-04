//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Hooks.rs
//=============================================================================//
// Module: Hooks
//
// Brief Description: Point a repository at its tracked `.githooks`.
//
// WHY THIS EXISTS:
// ================
//
// git clones neither hooks nor `core.hooksPath`: both live in the local
// configuration. A fresh clone therefore carries the tracked `.githooks`
// files and nothing points at them, so `pre-commit`, `post-checkout` and
// `post-merge` silently never run. One configuration key restores them, and
// libgit2 writes it, so this pass needs no `git` process at all.
//
// WHAT IT REFUSES:
// ================
//
// - A repository without `.githooks`: it is left alone, so a repository
//   that keeps its hooks in `.git/hooks` keeps working.
// - A dropped mode bit: a clone can lose the executable bit, so the tracked
//   hooks are marked executable in the same pass.
// - A write on a plan: `DryRun` names the key it would set and returns.
//=============================================================================//

use std::path::Path;

use crate::Interface::{
	Error::{Error, Result},
	Git::Repository::Repository,
};

/// The configuration key that points a repository at its hooks.
const Key:&str = "core.hooksPath";

/// The tracked directory the key points at.
const Tracked:&str = ".githooks";

/// Point `Target` at its tracked hooks, or report what it would do.
pub fn Apply(Target:&Repository, DryRun:bool) -> Result<String> {
	let Folder = Target.Path.join(Tracked);

	if !Folder.is_dir() {
		return Ok(format!("no {}, left alone", Tracked));
	}

	if DryRun {
		return Ok(format!("would set {}={}", Key, Tracked));
	}

	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Error::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Settings = Handle.config().map_err(|Cause| {
		Error::Git(format!("config {}: {}", Target.Path.display(), Cause))
	})?;

	Settings.set_str(Key, Tracked).map_err(|Cause| {
		Error::Git(format!("set {}: {}", Key, Cause))
	})?;

	let Marked = Mark(&Folder);

	Ok(format!(
		"set {}={}, {} hooks marked executable",
		Key, Tracked, Marked
	))
}

/// Mark every file in `Folder` executable and report how many changed.
#[cfg(unix)]
fn Mark(Folder:&Path) -> usize {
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

/// Report no mode change on a platform that has no such bit.
#[cfg(not(unix))]
fn Mark(_Folder:&Path) -> usize { 0 }

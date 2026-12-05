//! # Repository::Hooks: point a repository at its tracked `.githooks`
//!
//! ## What this is
//!
//! `core.hooksPath`, set to `.githooks` in one repository, plus the mode
//! bit that makes the tracked hooks executable.
//!
//! ## Why it exists
//!
//! git clones neither hooks nor `core.hooksPath`: both live in the local
//! configuration. A fresh clone therefore carries the tracked `.githooks`
//! files and nothing points at them, so `pre-commit`, `post-checkout` and
//! `post-merge` silently never run. One configuration key restores them,
//! and libgit2 writes it, so this pass needs no `git` process at all.
//!
//! ## What it refuses
//!
//! - A repository without `.githooks`: it is left alone, so a repository that
//!   keeps its hooks in `.git/hooks` keeps working.
//! - A vendored fork: `Dependency/<Vendor>/Dependency/**` is upstream's tree,
//!   not ours, so its hooks are neither pointed at nor marked.
//! - A dropped mode bit: a clone can lose the executable bit, so the tracked
//!   hooks are marked executable in the same pass.
//! - A write on a plan: `DryRun` names the key it would set and returns.
//!
//! Implementation detail: `Key`, `Tracked`, `Vendored` and `Mark` are used by
//! `Fn` alone.

use std::path::{Component, Path};

use crate::Runtime::Error::{Enum, Result::Type};

/// The configuration key that points a repository at its hooks.
const Key:&str = "core.hooksPath";

/// The tracked directory the key points at.
const Tracked:&str = ".githooks";

/// Point `Target` at its tracked hooks, or report what it would do.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	if Vendored(&Target.Path) {
		return Ok("vendored tree, left alone".to_string());
	}

	let Folder = Target.Path.join(Tracked);

	if !Folder.is_dir() {
		return Ok(format!("no {}, left alone", Tracked));
	}

	if DryRun {
		return Ok(format!("would set {}={}", Key, Tracked));
	}

	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Settings = Handle.config().map_err(|Cause| {
		Enum::Git(format!("config {}: {}", Target.Path.display(), Cause))
	})?;

	Settings
		.set_str(Key, Tracked)
		.map_err(|Cause| Enum::Git(format!("set {}: {}", Key, Cause)))?;

	let Marked = Mark(&Folder);

	Ok(format!("set {}={}, {} hooks marked executable", Key, Tracked, Marked))
}

/// Whether `At` is inside `Dependency/<Vendor>/Dependency`, the vendored fork.
fn Vendored(At:&Path) -> bool {
	let mut Seen = 0usize;

	for Each in At.components() {
		match Each {
			Component::Normal(Name) => {
				match Name.to_string_lossy().as_ref() {
					"Dependency" => {
						Seen += 1;

						if Seen == 2 {
							return true;
						}
					},

					_ => {},
				}
			},

			_ => {},
		}
	}

	false
}

/// Mark every file in `Folder` executable and report how many changed.
fn Mark(Folder:&Path) -> usize {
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

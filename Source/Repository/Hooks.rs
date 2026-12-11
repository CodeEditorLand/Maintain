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
//! Schema index: `Hooks` declares the operation and its two relations;
//! `Key` and `Tracked` stay beside `Fn` as implementation details.

use crate::Runtime::Error::{Enum, Result::Type};

pub mod Mark;

pub mod Vendored;

/// The configuration key that points a repository at its hooks.
const Key:&str = "core.hooksPath";

/// The tracked directory the key points at.
const Tracked:&str = ".githooks";

/// Point `Target` at its tracked hooks, or report what it would do.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	if Vendored::Fn(&Target.Path) {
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

	let Marked = Mark::Fn(&Folder);

	Ok(format!("set {}={}, {} hooks marked executable", Key, Tracked, Marked))
}


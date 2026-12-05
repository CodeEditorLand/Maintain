
//! # Repository::Absorb: move an embedded `.git` into `.git/modules`
//!
//! ## What this is
//!
//! `git submodule absorbgitdirs`, run once per repository through the
//! command seam.
//!
//! ## Why it exists
//!
//! A submodule checked out as a full repository carries a real `.git`
//! directory instead of the `.git` file that points into the parent's
//! `.git/modules` tree. The canonical layout is the pointer, and tooling
//! that walks the parent's module store misses a submodule that keeps its
//! own. Relocating the directory restores the layout in place.
//!
//! Placeholder: replaced when libgit2 exposes absorbgitdirs.
//!
//! libgit2 has no such call. `git_submodule_open` reads a submodule whose
//! `.git` directory is embedded, but nothing in the library relocates one:
//! the operation is a directory move plus a `gitdir:` pointer rewrite that
//! git performs in its own frontend. Until a libgit2 function exists, this
//! module reaches the command seam, and says so here rather than pretending
//! the call is native.
//!
//! ## What it refuses
//!
//! - A silent shell-out: the seam call is the whole body, and this doc
//!   names what would retire it.
//! - A write on a plan: `DryRun` returns before the seam is reached.
//! - A failure that stops the tree: a non-zero exit is reported per
//!   repository, because one odd checkout must not end the pass.

use crate::Runtime::Error::Result::Type;

/// Absorb the submodule git directories of `Target`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	if DryRun {
		return Ok("would run git submodule absorbgitdirs".to_string());
	}

	let Done = crate::Runtime::Command::Run::Fn(
		"git",
		&["submodule", "absorbgitdirs"],
		&Target.Path,
	)?;

	Ok(crate::Repository::Outcome::Fn(
		"submodule absorbgitdirs",
		&Done,
	))
}

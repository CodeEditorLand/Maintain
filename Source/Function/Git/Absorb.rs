//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Absorb.rs
//=============================================================================//
// Module: Absorb
//
// Brief Description: Move an embedded `.git` directory into `.git/modules`.
//
// WHY THIS EXISTS:
// ================
//
// A submodule checked out as a full repository carries a real `.git`
// directory instead of the `.git` file that points into the parent's
// `.git/modules` tree. The canonical layout is the pointer, and tooling that
// walks the parent's module store misses a submodule that keeps its own.
// Relocating the directory restores the layout in place.
//
// Placeholder: replaced when libgit2 exposes absorbgitdirs.
//
// libgit2 has no such call. `git_submodule_open` reads a submodule whose
// `.git` directory is embedded, but nothing in the library relocates one:
// the operation is a directory move plus a `gitdir:` pointer rewrite that
// git performs in its own frontend. Until a libgit2 function exists, this
// module reaches the command seam, and says so here rather than pretending
// the call is native.
//
// WHAT IT REFUSES:
// ================
//
// - A silent shell-out: the seam call is the whole body, and this doc names
//   what would retire it.
// - A write on a plan: `DryRun` returns before the seam is reached.
// - A failure that stops the tree: a non-zero exit is reported per
//   repository, because one odd checkout must not end the pass.
//=============================================================================//

use crate::Interface::{
	Error::Result,
	Git::Repository::Repository,
};

/// Absorb the submodule git directories of `Target`.
pub fn Apply(Target:&Repository, DryRun:bool) -> Result<String> {
	if DryRun {
		return Ok("would run git submodule absorbgitdirs".to_string());
	}

	let Done = crate::Function::Command::Run(
		"git",
		&["submodule", "absorbgitdirs"],
		&Target.Path,
	)?;

	Ok(crate::Function::Git::Outcome::Fn(
		"submodule absorbgitdirs",
		&Done,
	))
}

//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Garbage.rs
//=============================================================================//
// Module: Garbage
//
// Brief Description: Pack loose objects and expire unreachable ones.
//
// WHY THIS EXISTS:
// ================
//
// A repository that is fetched and rebuilt daily accumulates loose objects
// and unreachable ones. Packing them shrinks the object store and makes
// every later traversal cheaper, and expiring unreachable objects reclaims
// the space they still hold.
//
// Placeholder: replaced when libgit2 exposes a garbage collector.
//
// libgit2 has no equivalent. `git_packbuilder_write` can write a pack of
// reachable objects, but it neither repacks the existing store nor expires
// the unreachable objects, and the second half is the half that reclaims
// space. Until a collector exists, this module reaches the command seam with
// the flags the shell pass used.
//
// WHAT IT REFUSES:
// ================
//
// - A silent shell-out: the seam call is the whole body, and this doc names
//   what would retire it.
// - A failure that stops the tree: a non-zero exit is reported per
//   repository, because one locked index must not end the pass.
// - A write on a plan: `DryRun` returns before the seam is reached.
//=============================================================================//

use crate::Interface::{
	Error::Result,
	Git::Repository::Repository,
};

/// Collect the garbage of `Target`.
pub fn Apply(Target:&Repository, DryRun:bool) -> Result<String> {
	if DryRun {
		return Ok("would run git gc --prune=now".to_string());
	}

	let Done = crate::Function::Command::Run(
		"git",
		&["gc", "--prune=now"],
		&Target.Path,
	)?;

	Ok(crate::Function::Git::Outcome::Fn("gc --prune=now", &Done))
}

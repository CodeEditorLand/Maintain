//! # Repository::CommitGraph: write the commit-graph cache
//!
//! ## What this is
//!
//! `git commit-graph write --reachable --changed-paths`, run once per
//! repository through the command seam.
//!
//! ## Why it exists
//!
//! The commit-graph file is a binary index of ancestry that `git log`,
//! `git merge-base` and every reachability query read instead of walking the
//! object store. Writing it turns a deep history from a traversal into a
//! lookup, and recording the paths each commit changed speeds up the
//! history of a single file as well.
//!
//! ## Status
//!
//! The write is `git commit-graph write --reachable --changed-paths`,
//! through `Runtime::Command`. libgit2 has no producer for the on-disk
//! format: `git_revwalk` traverses ancestry and `git_graph_ahead_behind`
//! answers one question about it, but neither writes the file. The module
//! retires when libgit2 exposes a commit-graph writer.
//!
//! ## What it refuses
//!
//! - A silent shell-out: the seam call is the whole body, and this doc names
//!   what would retire it.
//! - A failure that stops the tree: a submodule with no pack file yet is
//!   reported per repository, not fatal.
//! - A write on a plan: `DryRun` returns before the seam is reached.

use crate::Runtime::Error::Result::Type;

/// Write the commit graph of `Target`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	if DryRun {
		return Ok("would run git commit-graph write --reachable".to_string());
	}

	let Done = crate::Runtime::Command::Run::Fn(
		"git",
		&["commit-graph", "write", "--reachable", "--changed-paths"],
		&Target.Path,
	)?;

	Ok(crate::Repository::Outcome::Fn("commit-graph write", &Done))
}

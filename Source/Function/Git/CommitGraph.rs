//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/CommitGraph.rs
//=============================================================================//
// Module: CommitGraph
//
// Brief Description: Write the commit-graph cache.
//
// WHY THIS EXISTS:
// ================
//
// The commit-graph file is a binary index of ancestry that `git log`,
// `git merge-base` and every reachability query read instead of walking the
// object store. Writing it turns a deep history from a traversal into a
// lookup, and recording the paths each commit changed speeds up the history
// of a single file as well.
//
// Placeholder: replaced when libgit2 exposes a commit-graph writer.
//
// libgit2 has no writer for the format. `git_revwalk` traverses ancestry and
// `git_graph_ahead_behind` answers one question about it, but the on-disk
// commit-graph file has no libgit2 producer. Until one exists, this module
// reaches the command seam with the flags the shell pass used.
//
// WHAT IT REFUSES:
// ================
//
// - A silent shell-out: the seam call is the whole body, and this doc names
//   what would retire it.
// - A failure that stops the tree: a submodule with no pack file yet is
//   reported per repository, not fatal.
// - A write on a plan: `DryRun` returns before the seam is reached.
//=============================================================================//

use crate::Interface::{
	Error::Result,
	Git::Repository::Repository,
};

/// Write the commit graph of `Target`.
pub fn Apply(Target:&Repository, DryRun:bool) -> Result<String> {
	if DryRun {
		return Ok(
			"would run git commit-graph write --reachable".to_string()
		);
	}

	let Done = crate::Function::Command::Run(
		"git",
		&[
			"commit-graph",
			"write",
			"--reachable",
			"--changed-paths",
		],
		&Target.Path,
	)?;

	Ok(crate::Function::Git::Outcome::Fn("commit-graph write", &Done))
}

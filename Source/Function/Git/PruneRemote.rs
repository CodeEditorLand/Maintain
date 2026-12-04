//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/PruneRemote.rs
//=============================================================================//
// Module: PruneRemote
//
// Brief Description: Drop remote-tracking references the remote no longer has.
//
// WHY THIS EXISTS:
// ================
//
// Remote-tracking references accumulate: a branch merged and deleted
// upstream leaves `refs/remotes/origin/<branch>` behind, and that clutter
// reaches every branch listing a person reads. Pruning asks the remote which
// references still exist and removes the rest, which libgit2 can do through
// `git_remote_prune`, so this module needs no `git` process.
//
// WHAT IT REFUSES:
// ================
//
// - A repository without `origin`: it is reported and left alone, because
//   there is no default remote to prune.
// - A failure that stops the tree: an unreachable remote is reported per
//   repository, so one offline submodule does not end the pass.
// - A network call on a plan: `DryRun` returns before the remote is
//   contacted.
//=============================================================================//

use crate::Interface::{
	Error::{Error, Result},
	Git::Repository::Repository,
};

/// The remote whose stale references are pruned.
const Origin:&str = "origin";

/// Prune the stale tracking references of `Target`.
pub fn Apply(Target:&Repository, DryRun:bool) -> Result<String> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Error::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Remote = match Handle.find_remote(Origin) {
		Ok(Remote) => Remote,

		Err(Cause) if Cause.code() == git2::ErrorCode::NotFound => {
			return Ok(format!("no {} remote, left alone", Origin));
		},

		Err(Cause) => {
			return Err(Error::Git(format!("remote {}: {}", Origin, Cause)));
		},
	};

	if DryRun {
		return Ok(format!("would prune {}", Origin));
	}

	match Remote.prune(None) {
		Ok(()) => Ok(format!("pruned {}", Origin)),
		Err(Cause) => Ok(format!("prune {} failed: {}", Origin, Cause)),
	}
}

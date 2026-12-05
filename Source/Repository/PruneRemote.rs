
//! # Repository::PruneRemote: drop stale remote-tracking references
//!
//! ## What this is
//!
//! `origin` pruned through `git_remote_prune`, run once per repository.
//!
//! ## Why it exists
//!
//! Remote-tracking references accumulate: a branch merged and deleted
//! upstream leaves `refs/remotes/origin/<branch>` behind, and that clutter
//! reaches every branch listing a person reads. Pruning asks the remote
//! which references still exist and removes the rest, which libgit2 can do
//! through `git_remote_prune`, so this module needs no `git` process.
//!
//! ## What it refuses
//!
//! - A repository without `origin`: it is reported and left alone, because
//!   there is no default remote to prune.
//! - A failure that stops the tree: an unreachable remote is reported per
//!   repository, so one offline submodule does not end the pass.
//! - A network call on a plan: `DryRun` returns before the remote is
//!   contacted.
//!
//! Implementation detail: `Origin` is used by `Fn` alone.

use crate::Runtime::Error::{Enum, Result::Type};

/// The remote whose stale references are pruned.
const Origin:&str = "origin";

/// Prune the stale tracking references of `Target`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Remote = match Handle.find_remote(Origin) {
		Ok(Remote) => Remote,

		Err(Cause) if Cause.code() == git2::ErrorCode::NotFound => {
			return Ok(format!("no {} remote, left alone", Origin));
		}

		Err(Cause) => {
			return Err(Enum::Git(format!("remote {}: {}", Origin, Cause)));
		}
	};

	if DryRun {
		return Ok(format!("would prune {}", Origin));
	}

	match Remote.prune(None) {
		Ok(()) => Ok(format!("pruned {}", Origin)),
		Err(Cause) => Ok(format!("prune {} failed: {}", Origin, Cause)),
	}
}

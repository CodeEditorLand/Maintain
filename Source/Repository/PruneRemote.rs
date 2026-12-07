//! # Repository::PruneRemote: drop the tracking references a remote no longer has
//!
//! ## What this is
//!
//! Every remote this tree declares, pruned through `git_remote_prune`, run
//! once per repository.
//!
//! ## Why it exists
//!
//! Remote-tracking references accumulate: a branch merged and deleted
//! upstream leaves a reference behind, and that clutter reaches every branch
//! listing a person reads. Pruning asks the remote which references still
//! exist and removes the rest, which libgit2 can do through
//! `git_remote_prune`, so this module needs no `git` process.
//!
//! The pass covers every remote rather than one named default: this tree
//! carries two by convention - `Source`, the fork, and `Parent`, the upstream
//! it mirrors - and a pass that pruned only the first would leave the second
//! to rot.
//!
//! ## What it refuses
//!
//! - A repository with no remotes: it is reported and left alone.
//! - A failure that stops the tree: an unreachable remote is reported per
//!   repository, so one offline submodule does not end the pass.
//! - A network call on a plan: `DryRun` returns before any remote is contacted.
//!
//! Implementation detail: `Names` is used by `Fn` alone.

use crate::Runtime::Error::{Enum, Result::Type};

/// Prune the stale tracking references of every remote of `Target`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let Declared = Handle.remotes().map_err(|Cause| {
		Enum::Git(format!("remotes {}: {}", Target.Path.display(), Cause))
	})?;

	let Names:Vec<String> = Declared
		.iter()
		.filter_map(|Each| Each.ok().flatten())
		.map(|Name| Name.to_string())
		.collect();

	if Names.is_empty() {
		return Ok("no remotes, left alone".to_string());
	}

	if DryRun {
		return Ok(format!("would prune {}", Names.join(", ")));
	}

	let mut Done:Vec<String> = Vec::new();

	for Name in Names {
		let mut Remote = match Handle.find_remote(&Name) {
			Ok(Found) => Found,

			Err(Cause) => {
				Done.push(format!("{}: {}", Name, Cause));

				continue;
			},
		};

		match Remote.prune(None) {
			Ok(()) => Done.push(format!("{} pruned", Name)),

			Err(Cause) => Done.push(format!("{} failed: {}", Name, Cause)),
		}
	}

	Ok(Done.join("; "))
}

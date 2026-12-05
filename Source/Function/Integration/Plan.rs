//=============================================================================//
// File Path: Element/Maintain/Source/Function/Integration/Plan.rs
//=============================================================================//
// Module: Plan
//
// Brief Description: The branch state every integration decision reads.
//
// WHY THIS EXISTS:
// ================
//
// Integrating a tree of repositories starts with one question per
// repository: which branch is it on, what does it track, how far has it
// drifted from that, and how much uncommitted work is in the way. Reading
// those four answers by hand before every merge is how a repository gets
// merged from the wrong branch, so the plan reads them from the repository
// itself and prints them in one block per repository.
//
// WHAT IT REFUSES:
// ================
//
// - A merge: the plan names the state and never moves a reference, so the
//   decision and the action stay with the owner.
// - A push: nothing here reaches a remote.
// - `--apply`: asking for a write is refused with the reason, because this
//   verb has no write to offer.
// - A second walk: the repositories come from `Git::Tree`, so this cannot
//   disagree with `repository status` about what the tree contains.
//=============================================================================//

use std::path::Path;

use crate::{
	Function::Git::{Status, Tree},
	Interface::{
		Error::{Error, Result},
		Git::Repository::Repository,
	},
};

/// Print the branch state of every repository, and never merge.
pub fn Fn(LandRoot:&Path, Apply:bool) -> Result<()> {
	if Apply {
		return Err(Error::Refused(
			"merges stay the owner's action: this verb plans only"
				.to_string(),
		));
	}

	for Each in Tree::Fn(LandRoot)? {
		Line(&Each)?;
	}

	println!("  note\tmerges stay the owner's action; nothing was written");

	Ok(())
}

/// Print one repository's branch, its upstream and the distance to it.
fn Line(Target:&Repository) -> Result<()> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Error::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let Branch = Head(&Handle);
	let Upstream = Tracked(&Handle, &Branch);
	let (Ahead, Behind) = Distance(&Handle, &Branch, Upstream.as_deref());
	let Changes = Status::Fn(Target)?.len();

	println!("  repo\t{}\t{}", Target.Name, Target.Path.display());

	println!(
		"  branch\t{}\tupstream\t{}\tahead\t{}\tbehind\t{}\tchanges\t{}",
		Branch,
		Shown(Upstream.as_deref()),
		Ahead,
		Behind,
		Changes
	);

	Ok(())
}

/// The branch the repository's head names, or a word when it names none.
fn Head(Handle:&git2::Repository) -> String {
	let Reference = match Handle.head() {
		Ok(Each) => Each,

		Err(_) => return "unborn".to_string(),
	};

	match Reference.shorthand() {
		Some(Name) => Name.to_string(),

		None => "detached".to_string(),
	}
}

/// The remote-tracking branch a local branch tracks, when it tracks one.
fn Tracked(Handle:&git2::Repository, Branch:&str) -> Option<String> {
	let Local = match Handle.find_branch(Branch, git2::BranchType::Local) {
		Ok(Each) => Each,

		Err(_) => return None,
	};

	let Upstream = match Local.upstream() {
		Ok(Each) => Each,

		Err(_) => return None,
	};

	Upstream.name().ok().flatten().map(str::to_string)
}

/// How far a local branch is ahead of and behind its upstream.
fn Distance(
	Handle:&git2::Repository,
	Branch:&str,
	Upstream:Option<&str>,
) -> (usize, usize) {
	let Upstream = match Upstream {
		Some(Each) => Each,

		None => return (0, 0),
	};

	let Local = match Target(Handle, Branch) {
		Some(Each) => Each,

		None => return (0, 0),
	};

	let Remote = match Target(Handle, Upstream) {
		Some(Each) => Each,

		None => return (0, 0),
	};

	match Handle.graph_ahead_behind(Local, Remote) {
		Ok((Ahead, Behind)) => (Ahead, Behind),

		Err(_) => (0, 0),
	}
}

/// The commit one revision names.
fn Target(Handle:&git2::Repository, Rev:&str) -> Option<git2::Oid> {
	let Object = match Handle.revparse_single(Rev) {
		Ok(Each) => Each,

		Err(_) => return None,
	};

	match Object.peel_to_commit() {
		Ok(Each) => Some(Each.id()),

		Err(_) => None,
	}
}

/// The word a report prints for an absent upstream.
fn Shown(Upstream:Option<&str>) -> &str {
	match Upstream {
		Some(Each) => Each,

		None => "-",
	}
}

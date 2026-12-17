//! # Integration::Plan: the branch state every integration decision reads
//!
//! ## What this is
//!
//! The plan: one block per repository, naming its branch, the upstream that
//! branch tracks, how far ahead and behind it sits, and how many paths
//! differ from the last commit.
//!
//! ## Why it exists
//!
//! Integrating a tree of repositories starts with one question per
//! repository: which branch is it on, what does it track, how far has it
//! drifted from that, and how much uncommitted work is in the way. Reading
//! those four answers by hand before every merge is how a repository gets
//! merged from the wrong branch, so the plan reads them from the repository
//! itself and prints them in one block per repository.
//!
//! ## What it refuses
//!
//! - A merge: the plan names the state and never moves a reference, so the
//!   decision and the action stay with the owner.
//! - A push: nothing here reaches a remote.
//! - `--apply`: asking for a write is refused with the reason, because this
//!   verb has no write to offer.
//! - A second walk: the repositories come from the repository context, so this
//!   cannot disagree with `repository status` about the tree.
//!
//! Implementation detail: `Line`, `Head`, `Tracked`, `Distance`, `Target`
//! and `Shown` are the six steps of that one report.

use std::{fmt::Write as _, path::Path};

use crate::{
	Repository::{Status, Tree},
	Runtime::{
		Error::{Enum, Result::Type},
		Pool,
	},
};

/// Print the branch state of every repository, and never merge.
pub fn Fn(LandRoot:&Path, Apply:bool) -> Type<()> {
	if Apply {
		return Err(Enum::Refused(
			"merges stay the owner's action: this verb plans only".to_string(),
		));
	}

	let Tree = Tree::Fn(LandRoot)?;

	let Blocks = Pool::Fn(&Tree, |Target| Block(Target))?;

	for Each in Blocks {
		print!("{}", Each);
	}

	println!("  note	merges stay the owner's action; nothing was written");

	Ok(())
}

/// Render one repository's branch, its upstream and the distance to it.
fn Block(Target:&crate::Repository::Struct) -> Type<String> {
	let mut Out = String::new();

	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let Branch = Head(&Handle);

	let Upstream = Tracked(&Handle, &Branch);

	let (Ahead, Behind) = Distance(&Handle, &Branch, Upstream.as_deref());

	let Changes = Status::Fn(Target)?.len();

	let _ = writeln!(Out, "  repo	{}	{}", Target.Name, Target.Path.display());

	let _ = writeln!(
		Out,
		"  branch	{}	upstream	{}	ahead	{}	behind	{}	changes	{}",
		Branch,
		Shown(Upstream.as_deref()),
		Ahead,
		Behind,
		Changes
	);

	Ok(Out)
}

/// The branch the repository's head names, or a word when it names none.
fn Head(Handle:&git2::Repository) -> String {
	let Reference = Backplane::Recover! {
		Result: Handle.head(),

		Miss: return "unborn".to_string(),
	};

	match Reference.shorthand() {
		Ok(Name) => Name.to_string(),

		Err(_) => "detached".to_string(),
	}
}

/// The remote-tracking branch a local branch tracks, when it tracks one.
fn Tracked(Handle:&git2::Repository, Branch:&str) -> Option<String> {
	let Local = Backplane::Recover! {
		Result: Handle.find_branch(Branch, git2::BranchType::Local),

		Miss: return None,
	};

	let Upstream = Backplane::Recover! {
		Result: Local.upstream(),

		Miss: return None,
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

	// The same commit is ahead by zero and behind by zero without walking
	// either graph, which is the common case for a tree that was just synced.
	match Local == Remote {
		true => return (0, 0),

		false => {},
	}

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

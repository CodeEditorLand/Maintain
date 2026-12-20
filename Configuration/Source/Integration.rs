//! # Integration: what an integration decision reads before it merges
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Apply:bool) -> Type<()>`: prints one block per
//!   repository with branch, upstream, ahead/behind distance and change count,
//!   then a note that nothing was written.
//! - `MUST NOT` merge, push or move a reference; the report is read-only.
//! - Refuses `Apply = true` (mechanism: `Result` returns `Enum::Refused`).
//! - `MUST` walk repositories through `Repository::Tree` and read changes
//!   through `Repository::Status`.
//!
//! ## Limits
//!
//! - Ahead/behind distance collapses to `(0, 0)` when `graph_ahead_behind`
//!   fails or a revision cannot be resolved.
//! - Does not verify that the printed branch is safe to merge; the decision
//!   stays the owner's.
//!
//! Implementation detail: `Block`, `Head`, `Tracked`, `Distance`, `Target` and
//! `Shown` are private steps of `Fn`.

use std::{fmt::Write as _, path::Path};

use crate::{
	Repository::{Status, Tree},
	Runtime::{
		Error::{Enum, Result::Type},
		Pool,
	},
};

/// Print the branch state of every repository, and never merge.
///
/// # Errors
///
/// Returns `Enum::Refused` when `Apply` is true, and propagates errors from
/// `Repository::Tree`, the pool, repository open, status and git graph reads.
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

	println!("  note\tmerges stay the owner's action; nothing was written");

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

	let _ = writeln!(Out, "  repo\t{}\t{}", Target.Name, Target.Path.display());

	let _ = writeln!(
		Out,

		"  branch\t{}\tupstream\t{}\tahead\t{}\tbehind\t{}\tchanges\t{}",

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

	let Reference = Compositional::Recover! {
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

	let Local = Compositional::Recover! {
		Result: Handle.find_branch(Branch, git2::BranchType::Local),

		Miss: return None,
	};

	let Upstream = Compositional::Recover! {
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

	let Upstream = M!(Take_Some_Or(Upstream, Each, return (0, 0)));

	let Local = M!(Take_Some_Or(Target(Handle, Branch), Each, return (0, 0)));

	let Remote =
		M!(Take_Some_Or(Target(Handle, Upstream), Each, return (0, 0)));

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

	let Object =
		M!(Take_Ok_Or(Handle.revparse_single(Rev), Each, _, return None));

	match Object.peel_to_commit() {
		Ok(Each) => Some(Each.id()),

		Err(_) => None,
	}
}

/// The word a report prints for an absent upstream.
fn Shown(Upstream:Option<&str>) -> &str {

	M!(Take_Some_Or(Upstream, Each, "-"))
}

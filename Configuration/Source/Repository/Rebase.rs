//! # Repository::Rebase: every `Integration` replayed onto its `Current`
//!
//! ## What this is
//!
//! The `Rebase` operation: for every repository that carries an `Integration`
//! branch, that branch rebuilt to sit on `Current` - moved forward when it has
//! nothing of ours, replayed commit by commit when it has patches, left alone
//! when it already contains the mirror.
//!
//! ## Why it exists
//!
//! The tree's contract is two names: `Current` mirrors a fork's parent, and
//! `Integration` carries our patches on top of it. `Merge` brings a fork's
//! upstream in from `Parent`, but nothing brought our own `Integration`
//! forward once `Current` moved, so a branch that is meant to be a patch set
//! on the newest `Current` quietly becomes a patch set on an older one - and a
//! fork's working tree, which stands on `Integration`, keeps building the old
//! bytes. One verb answers "does `Integration` have everything `Current` has"
//! for the whole tree, and does the repair.
//!
//! The replay is a tree operation and not a checkout: each of our commits is
//! applied to the growing base with a three-way merge of trees into an index
//! that exists only in memory, so no branch is switched, no `git` process runs,
//! and a repository standing on some third branch keeps its work tree
//! untouched. Only the reference moves, and only after the whole replay has
//! succeeded.
//!
//! ## What it refuses
//!
//! - A write to `Current`: the mirror is somebody else's bytes and is only ever
//!   read here, so the branch that receives work is `Integration`.
//! - A process: the replay is libgit2's own tree merge, so nothing depends on a
//!   work tree being in a state a command line would accept.
//! - A conflict: a merge that conflicts stops the replay before any reference
//!   moves, so the branch is never left half-rebased.
//! - A moved ref over a modified work tree: a repository standing on
//!   `Integration` is only moved when its tracked files are clean, because its
//!   files have to follow the branch; untracked paths do not block a replay.
//! - A write on `--DryRun`: the plan is printed and no reference moves.
//! - A repository with no `Integration`: counted as skipped, because a mirror
//!   with no patch branch has nothing to bring forward.
//!
//! Implementation detail: `Distance`, `Measure`, `Tip`, `Here`, `Move`,
//! `Replay`, `Walk`, `Empty`, `Dirty` and `Conflicts` are used by `Fn` alone.

use std::path::Path;

use FactoryMacro::T;

use crate::Runtime::{
	Error::Result::Type,
	Report::{self, Word},
};

/// The branch that is only ever read: a fork's mirror of its parent.
const Mirror:&str = "Current";

/// The branch that receives the work: our patches, replayed onto `Mirror`.
const Patch:&str = "Integration";

/// How far one repository's two branches sit apart, and the commits they name.
struct Distance {
	/// Commits `Patch` carries that `Mirror` does not.
	Ahead:usize,

	/// Commits `Mirror` carries that `Patch` does not.
	Behind:usize,

	/// The commit `Patch` names.
	From:git2::Oid,

	/// The commit `Mirror` names.
	Onto:git2::Oid,
}

/// Bring every `Integration` up to its `Current`, and never touch `Current`.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Branch, &[Patch, "onto", Mirror]);

	let mut Moved = 0usize;

	let mut Replayed = 0usize;

	let mut Already = 0usize;

	let mut Skipped = 0usize;

	let mut Missing = 0usize;

	let mut Failed = 0usize;

	for Each in &Tree {
		let Handle = match git2::Repository::open(&Each.Path) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		if Handle.find_branch(Patch, git2::BranchType::Local).is_err() {
			Skipped += 1;

			continue;
		}

		let Some(Distance) = Measure(&Handle) else {
			Missing += 1;

			Report::Warn(
				&Each.Path.display().to_string(),
				Word::Branch,
				&format!("no {} branch to bring it up to", Mirror),
			);

			continue;
		};

		if Distance.Behind == 0 {
			Already += 1;

			continue;
		}

		// Nothing of ours to replay: the branch is a strict ancestor of the
		// mirror, so the repair is a move and not a rewrite.
		if Distance.Ahead == 0 {
			Moved += 1;

			Report::Detail(
				Word::Branch,
				&[
					&Each.Name,
					Patch,
					&format!("fast-forward {} commit(s)", Distance.Behind),
					crate::Runtime::Report::Phase::Fn(
						DryRun, "planned", "done",
					),
				],
			);

			if DryRun {
				continue;
			}

			match Move(&Handle, Each, Distance.Onto) {
				Ok(()) => {},

				Err(Why) => {
					Failed += 1;

					Report::Warn(
						&Each.Path.display().to_string(),
						Word::Branch,
						&Why,
					);
				},
			}

			continue;
		}

		Replayed += 1;

		Report::Detail(
			Word::Branch,
			&[
				&Each.Name,
				Patch,
				&format!("replay {} commit(s) onto {}", Distance.Ahead, Mirror),
				crate::Runtime::Report::Phase::Fn(DryRun, "planned", "done"),
			],
		);

		if DryRun {
			continue;
		}

		match Replay(&Handle, Each, Distance.From, Distance.Onto) {
			Ok(()) => {},

			Err(Why) => {
				Failed += 1;

				Report::Warn(
					&Each.Path.display().to_string(),
					Word::Branch,
					&Why,
				);
			},
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Moved.to_string(),
			crate::Runtime::Report::Phase::Fn(
				DryRun,
				"to fast-forward",
				"fast-forwarded",
			),
			&Replayed.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to replay", "replayed"),
			&Already.to_string(),
			"already",
			&Skipped.to_string(),
			"no integration",
			&Missing.to_string(),
			"no current",
			&Failed.to_string(),
			"failed",
		],
	);

	Ok(())
}

/// How far `Patch` sits from `Mirror`, or `None` when either is absent.
fn Measure(Handle:&git2::Repository) -> Option<Distance> {
	let Onto = Tip(Handle, Mirror)?;

	let From = Tip(Handle, Patch)?;

	let (Ahead, Behind) = Handle.graph_ahead_behind(From, Onto).ok()?;

	Some(Distance { Ahead, Behind, From, Onto })
}

/// The commit one local branch names.
fn Tip(Handle:&git2::Repository, Name:&str) -> Option<git2::Oid> {
	Handle
		.find_branch(Name, git2::BranchType::Local)
		.ok()
		.and_then(|Each| Each.get().peel_to_commit().ok())
		.map(|Each| Each.id())
}

/// The branch the repository's head names, or `None` when it names none.
fn Here(Handle:&git2::Repository) -> Option<String> {
	Handle
		.head()
		.ok()
		.and_then(|Each| Each.shorthand().ok().map(str::to_string))
}

/// Point `Patch` at `Tip`, carrying the work tree along when it stands there.
fn Move(
	Handle:&git2::Repository,

	Target:&crate::Repository::Struct,

	Tip:git2::Oid,
) -> Result<(), String> {
	let Standing = Here(Handle).as_deref() == Some(Patch);

	if Standing {
		// The files have to follow the branch, so the tree is checked out
		// before the reference moves: `HEAD` is still the old tip here, which
		// is what makes libgit2 see a difference to write. A checkout that
		// refuses returns with the reference untouched.
		if Dirty(Target).map_err(|Cause| format!("status: {}", Cause))? {
			return Err(
				"standing on Integration with a modified work tree".to_string()
			);
		}

		let Object = Handle
			.find_object(Tip, None)
			.map_err(|Cause| format!("object {}: {}", Tip, Cause))?;

		let mut Options = git2::build::CheckoutBuilder::new();

		Options.safe();

		Handle
			.checkout_tree(&Object, Some(&mut Options))
			.map_err(|Cause| format!("checkout: {}", Cause))?;
	}

	Handle
		.reference("refs/heads/Integration", Tip, true, "Rebase")
		.map_err(|Cause| format!("move {}: {}", Patch, Cause))?;

	Ok(())
}

/// Rebuild `Patch` on top of `Onto` commit by commit, then move it there.
fn Replay(
	Handle:&git2::Repository,

	Target:&crate::Repository::Struct,

	From:git2::Oid,

	Onto:git2::Oid,
) -> Result<(), String> {
	let Signature = Handle
		.signature()
		.or_else(|_| git2::Signature::now("Maintain", "Maintain@Editor.Land"))
		.map_err(|Cause| format!("signature: {}", Cause))?;

	let mut Base = Onto;

	for Each in Walk(Handle, From, Onto)? {
		let Commit = Handle
			.find_commit(Each)
			.map_err(|Cause| format!("commit {}: {}", Each, Cause))?;

		// A root commit has no parent to be the merge base, so the empty tree
		// stands in for it and every path reads as an addition.
		let Ancestor = match Commit.parent(0) {
			Ok(Parent) => {
				Parent.tree().map_err(|Cause| {
					format!("tree {}: {}", Parent.id(), Cause)
				})?
			},

			Err(_) => Empty(Handle)?,
		};

		let Parent = Handle
			.find_commit(Base)
			.map_err(|Cause| format!("commit {}: {}", Base, Cause))?;

		let Ours = Parent
			.tree()
			.map_err(|Cause| format!("tree {}: {}", Parent.id(), Cause))?;

		let Theirs = Commit
			.tree()
			.map_err(|Cause| format!("tree {}: {}", Commit.id(), Cause))?;

		let mut Index = Handle
			.merge_trees(&Ancestor, &Ours, &Theirs, None)
			.map_err(|Cause| format!("merge {}: {}", Commit.id(), Cause))?;

		if Index.has_conflicts() {
			return Err(format!(
				"{} conflicted path(s) replaying {}",
				Conflicts(&Index),
				&crate::Repository::Short::Fn(Commit.id())
			));
		}

		let Written = Index
			.write_tree_to(Handle)
			.map_err(|Cause| format!("write-tree: {}", Cause))?;

		let Object = Handle
			.find_tree(Written)
			.map_err(|Cause| format!("tree {}: {}", Written, Cause))?;

		Base = Handle
			.commit(
				None,
				&Commit.author(),
				&Signature,
				T!(Commit.message() |> Default),
				&Object,
				&[&Parent],
			)
			.map_err(|Cause| format!("commit: {}", Cause))?;
	}

	Move(Handle, Target, Base)
}

/// The commits `Patch` carries that `Mirror` does not, oldest first.
fn Walk(
	Handle:&git2::Repository,

	From:git2::Oid,

	Onto:git2::Oid,
) -> Result<Vec<git2::Oid>, String> {
	let mut Walk =
		Handle.revwalk().map_err(|Cause| format!("revwalk: {}", Cause))?;

	Walk.push(From).map_err(|Cause| format!("walk {}: {}", From, Cause))?;

	Walk.hide(Onto).map_err(|Cause| format!("walk {}: {}", Onto, Cause))?;

	let mut Found:Vec<git2::Oid> = Walk.filter_map(|Each| Each.ok()).collect();

	Found.reverse();

	Ok(Found)
}

/// The tree with no entries, for a commit that has no parent.
fn Empty(Handle:&git2::Repository) -> Result<git2::Tree<'_>, String> {
	let Written = Handle
		.treebuilder(None)
		.and_then(|Builder| Builder.write())
		.map_err(|Cause| format!("empty tree: {}", Cause))?;

	Handle.find_tree(Written).map_err(|Cause| format!("empty tree: {}", Cause))
}

/// Whether the work tree holds a tracked change a checkout would overwrite.
fn Dirty(Target:&crate::Repository::Struct) -> Type<bool> {
	let Changes = crate::Repository::Status::Fn(Target)?;

	Ok(Changes.iter().any(|Each| {
		!matches!(Each.Kind, crate::Repository::Change::Kind::Enum::Untracked)
	}))
}

/// How many paths the index reports as conflicted.
fn Conflicts(Index:&git2::Index) -> usize {
	Index.conflicts().map(|Each| Each.flatten().count()).unwrap_or(0)
}

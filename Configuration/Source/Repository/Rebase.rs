//! # Repository::Rebase: every `Integration` replayed onto its `Current`
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, Whole: bool, DryRun: bool) -> Type<()>`: for every
//!   repository in scope with an `Integration` branch, fast-forward it to
//!   `Current` when it has no own commits, replay its commits onto `Current`
//!   otherwise, and leave it alone when `Current` is already contained.
//! - `MUST NOT` write `Current`; only `Integration` is moved (mechanism: only
//!   `refs/heads/Integration` is updated).
//! - `MUST NOT` move `Integration` when the replay conflicts (mechanism:
//!   `Result` returned before `Move`).
//! - `MUST NOT` move a checked-out `Integration` over a modified work tree
//!   (mechanism: `Dirty` check in `Move` returning `Err` before the reference
//!   update).
//! - `MUST NOT` move any reference when `DryRun` is true (mechanism: early
//!   `continue` before `Move`/`Replay`).
//! - Refuses a failed move or replay per repository by warning and counting it
//!   failed (mechanism: `match` on `Move`/`Replay`).
//!
//! ## Limits
//!
//! - Does not clean up commits written during a replay that later fails; only
//!   the reference stays unchanged.
//! - Does not treat an untracked path as dirty for a checkout.
//! - Does not report a repository that cannot be opened; it is skipped
//!   silently.
//!
//! Implementation detail: `Mirror`, `Patch`, `Distance`, `Measure`, `Tip`,
//! `Here`, `Move`, `Replay`, `Walk`, `Empty`, `Dirty` and `Conflicts` are used
//! by `Fn` alone.

use std::path::Path;

use Evidential::Word;

use crate::Runtime::{Error::Result::Type, Report};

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
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved.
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
		let Handle = M!(Take_Ok_Or(
			git2::Repository::open(&Each.Path),

			Found,

			_,

			continue
		));

		if Handle.find_branch(Patch, git2::BranchType::Local).is_err() {
			Skipped += 1;

			continue;
		}

		let Distance = M!(Let_Some(Measure(&Handle), Distance, {
			Missing += 1;

			Report::Warn(
				&Each.Path.display().to_string(),

				Word::Branch,

				&format!("no {} branch to bring it up to", Mirror),
			);

			continue;
		}));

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
		if M!(Dirty(Target) |> Context("status"))? {
			return Err(
				"standing on Integration with a modified work tree".to_string()
			);
		}

		let Object = Handle
			.find_object(Tip, None)
			.map_err(|Cause| format!("object {}: {}", Tip, Cause))?;

		let mut Options = git2::build::CheckoutBuilder::new();

		Options.safe();

		M!(Handle
			.checkout_tree(&Object, Some(&mut Options))
			|> Context("checkout"))?;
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

	let Signature = M!(Handle
		.signature()
		.or_else(|_| git2::Signature::now("Maintain", "Maintain@Editor.Land"))
		|> Context("signature"))?;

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

		let Written = M!(Index
			.write_tree_to(Handle)
			|> Context("write-tree"))?;

		let Object = Handle
			.find_tree(Written)
			.map_err(|Cause| format!("tree {}: {}", Written, Cause))?;

		Base = M!(Handle
			.commit(
				None,

				&Commit.author(),

				&Signature,

				M!(Commit.message() |> Default),

				&Object,

				&[&Parent],
			)
			|> Context("commit"))?;
	}

	Move(Handle, Target, Base)
}

/// The commits `Patch` carries that `Mirror` does not, oldest first.
fn Walk(
	Handle:&git2::Repository,

	From:git2::Oid,

	Onto:git2::Oid,
) -> Result<Vec<git2::Oid>, String> {

	let mut Walk = M!(Handle.revwalk() |> Context("revwalk"))?;

	Walk.push(From).map_err(|Cause| format!("walk {}: {}", From, Cause))?;

	Walk.hide(Onto).map_err(|Cause| format!("walk {}: {}", Onto, Cause))?;

	let mut Found:Vec<git2::Oid> = Walk.filter_map(|Each| Each.ok()).collect();

	Found.reverse();

	Ok(Found)
}

/// The tree with no entries, for a commit that has no parent.
fn Empty(Handle:&git2::Repository) -> Result<git2::Tree<'_>, String> {

	let Written = M!(Handle
		.treebuilder(None)
		.and_then(|Builder| Builder.write())
		|> Context("empty tree"))?;

	M!(Handle.find_tree(Written) |> Context("empty tree"))
}

/// Whether the work tree has any change other than an untracked path.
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

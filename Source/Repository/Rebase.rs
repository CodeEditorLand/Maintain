//! # Repository::Rebase: every `Integration` brought up to its `Current`
//!
//! ## What this is
//!
//! The `Rebase` operation: for every repository that carries an `Integration`
//! branch, that branch made to contain everything `Current` carries - moved
//! forward when it has nothing of its own, replayed onto `Current` when it has
//! patches, left alone when it already contains it.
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
//! ## What it refuses
//!
//! - A write to `Current`: the mirror is somebody else's bytes and is only ever
//!   read here, so the branch that receives work is `Integration`.
//! - A force: the replay is `git rebase Current Integration`, which refuses on
//!   a dirty work tree and leaves the repository exactly where it was.
//! - A silent conflict: a replay that stops is aborted and reported, so a
//!   half-rebased branch is never left behind for the next verb to trip over.
//! - A write on `--DryRun`: the plan is printed and no reference moves.
//! - A repository with no `Integration`: counted as skipped, because a mirror
//!   with no patch branch has nothing to bring forward.
//!
//! Implementation detail: `Distance`, `Here`, `Forward`, `Replay` and `First`
//! are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::{
	Error::Result::Type,
	Report::{self, Word},
};

/// The branch that is only ever read: a fork's mirror of its parent.
const Mirror:&str = "Current";

/// The branch that receives the work: our patches, replayed onto `Mirror`.
const Patch:&str = "Integration";

/// Bring every `Integration` up to its `Current`, and never touch `Current`.
pub fn Fn(Root:&Path, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Tree::Fn(Root)?;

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

		let Some((Ahead, Behind)) = Distance(&Handle) else {
			Missing += 1;

			Report::Warn(
				&Each.Path.display().to_string(),
				Word::Branch,
				&format!("no {} branch to bring it up to", Mirror),
			);

			continue;
		};

		if Behind == 0 {
			Already += 1;

			continue;
		}

		// Nothing of ours to replay: the branch is a strict ancestor of the
		// mirror, so the repair is a move and not a rewrite.
		if Ahead == 0 {
			Moved += 1;

			Report::Detail(
				Word::Branch,
				&[
					&Each.Name,
					Patch,
					&format!("fast-forward {} commit(s)", Behind),
					match DryRun {
						true => "planned",

						false => "done",
					},
				],
			);

			if DryRun {
				continue;
			}

			if !Forward(&Handle, Each)? {
				Failed += 1;
			}

			continue;
		}

		Replayed += 1;

		Report::Detail(
			Word::Branch,
			&[
				&Each.Name,
				Patch,
				&format!(
					"replay {} commit(s) onto {} commit(s)",
					Ahead, Behind
				),
				match DryRun {
					true => "planned",

					false => "done",
				},
			],
		);

		if DryRun {
			continue;
		}

		if !Replay(Each)? {
			Failed += 1;
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Moved.to_string(),
			match DryRun {
				true => "to fast-forward",

				false => "fast-forwarded",
			},
			&Replayed.to_string(),
			match DryRun {
				true => "to replay",

				false => "replayed",
			},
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

/// How far `Integration` sits from `Current`: its own commits, then the
/// mirror's.
fn Distance(Handle:&git2::Repository) -> Option<(usize, usize)> {
	let Onto = Tip(Handle, Mirror)?;

	let From = Tip(Handle, Patch)?;

	Handle.graph_ahead_behind(From, Onto).ok()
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

/// Move `Integration` to `Current` when there is nothing of ours to replay.
fn Forward(
	Handle:&git2::Repository,
	Each:&crate::Repository::Struct,
) -> Type<bool> {
	let Here = Here(Handle);

	// `git branch -f` refuses to move the branch a work tree stands on, and a
	// fork's work tree stands on `Integration` - there the move is a
	// fast-forward merge, which is the same reference update.
	let Done = if Here.as_deref() == Some(Patch) {
		crate::Runtime::Command::Run::Fn(
			"git",
			&["merge", "--ff-only", Mirror],
			&Each.Path,
		)?
	} else {
		crate::Runtime::Command::Run::Fn(
			"git",
			&["branch", "-f", Patch, Mirror],
			&Each.Path,
		)?
	};

	if Done.Code == 0 {
		return Ok(true);
	}

	Report::Warn(
		&Each.Path.display().to_string(),
		Word::Branch,
		&format!("fast-forward: {}", First(&Done.Stderr)),
	);

	Ok(false)
}

/// Replay `Integration` onto `Current`, aborting the replay when it stops.
fn Replay(Each:&crate::Repository::Struct) -> Type<bool> {
	let Done = crate::Runtime::Command::Run::Fn(
		"git",
		&["rebase", Mirror, Patch],
		&Each.Path,
	)?;

	if Done.Code == 0 {
		return Ok(true);
	}

	// A replay that stopped holds the repository in a rebase state. Reading
	// the state from a fresh handle is what separates "the rebase conflicted"
	// from "the rebase refused to start", because only the first leaves
	// anything to abort.
	let State = git2::Repository::open(&Each.Path)
		.map(|Handle| Handle.state())
		.unwrap_or(git2::RepositoryState::Clean);

	let Stopped = matches!(
		State,
		git2::RepositoryState::Rebase
			| git2::RepositoryState::RebaseInteractive
			| git2::RepositoryState::RebaseMerge
	);

	let Aborted = match Stopped {
		true => {
			crate::Runtime::Command::Run::Fn(
				"git",
				&["rebase", "--abort"],
				&Each.Path,
			)?
		},

		false => crate::Runtime::Command::Output::Struct::default(),
	};

	Report::Warn(
		&Each.Path.display().to_string(),
		Word::Branch,
		&match (Stopped, Aborted.Code) {
			(true, 0) => {
				format!("replay stopped, aborted: {}", First(&Done.Stderr))
			},

			(true, _) => {
				format!(
					"replay stopped, abort failed: {}",
					First(&Aborted.Stderr)
				)
			},

			(false, _) => format!("replay refused: {}", First(&Done.Stderr)),
		},
	);

	Ok(false)
}

/// The first line of a program's complaint, or a word when it made none.
fn First(Text:&str) -> String {
	Text.lines()
		.find(|Each| !Each.trim().is_empty())
		.map(|Each| Each.trim().to_string())
		.unwrap_or_else(|| "no message".to_string())
}

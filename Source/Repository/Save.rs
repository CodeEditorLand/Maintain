//! # Repository::Save: add, commit, push and pull every repository
//!
//! ## What this is
//!
//! One sweep over the tree's repositories: stage every change, commit it
//! with the same command the caller's `ecommit` alias names, push, then
//! pull.
//!
//! ## Why it exists
//!
//! The tree is a set of repositories that are edited together, and a change
//! that lands in one checkout but not in the next is a half-saved tree. The
//! sweep is one verb so the order - add, commit, push, pull - is decided
//! once, and a repository that fails is reported and skipped rather than
//! ending the pass.
//!
//! The commit is this crate's own, not a call to `git ecommit`: that alias
//! lives in one machine's `~/.gitconfig`, and a sweep that depends on it
//! commits nothing anywhere else. The command it names -
//! `git commit -a --allow-empty-message -m ""` - is written here once, so
//! every checkout commits the same way.
//!
//! ## What it refuses
//!
//! - A missing alias as a dependency: the commit command is built here, so no
//!   `.gitconfig` is required.
//! - A failure that ends the sweep: a repository whose push is rejected is
//!   reported and the next repository is still saved.
//! - A write on `--DryRun`: the repository list is printed and nothing runs.
//! - A guessed repository: the list comes from `Repository::Tree`, so the sweep
//!   and `repository status` see the same tree.
//!
//! Implementation detail: `Step` and `Commit` are the sweep's own, used only
//! by `Fn`.

use std::path::Path;

use crate::Runtime::{
	Command,
	Error::Result::Type,
	Report::{self, Word},
};

/// Save every repository of the tree.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Tree::Fn(LandRoot)?;

	Report::Line(
		Word::Save,
		&["repositories", &Tree.len().to_string(), "commit", "programmatic"],
	);

	let mut Saved = 0usize;

	for Target in &Tree {
		Report::Detail(Word::Repository, &[&Target.Path.display().to_string()]);

		if DryRun {
			Saved += 1;

			continue;
		}

		Step(&Target.Path, &["add", "."], "add");

		Commit(&Target.Path);

		Step(&Target.Path, &["push"], "push");

		Step(&Target.Path, &["pull"], "pull");

		Saved += 1;
	}

	Report::Detail(Word::Done, &[&Saved.to_string(), "processed"]);

	Ok(())
}

/// Commit every staged change with the empty message the alias allows.
///
/// The command is the one the caller's `ecommit` alias names. A repository
/// with nothing staged exits non-zero with "nothing to commit", which is a
/// normal state of a sweep rather than a failure, so it is not warned about.
fn Commit(At:&Path) {
	match Command::Run::Fn(
		"git",
		&["commit", "-a", "--allow-empty-message", "-m", ""],
		At,
	) {
		Ok(Done) => {
			match Done.Code {
				0 => {},

				_ => {
					let Quiet = Done.Stdout.contains("nothing to commit")
						|| Done.Stderr.contains("nothing to commit")
						|| Done.Stdout.contains("no changes added");

					match Quiet {
						true => {},

						false => {
							Report::Warn(
								&At.display().to_string(),
								Word::Commit,
								&format!("exited {}", Done.Code),
							);
						},
					}
				},
			}
		},

		Err(Cause) => {
			Report::Warn(
				&At.display().to_string(),
				Word::Commit,
				&Cause.to_string(),
			);
		},
	}
}

/// Run one git step in one repository, reporting a failure and continuing.
fn Step(At:&Path, Args:&[&str], Name:&str) {
	match Command::Run::Fn("git", Args, At) {
		Ok(Done) => {
			match Done.Code {
				0 => {},

				Code => {
					Report::Warn(
						&At.display().to_string(),
						Word::Repository,
						&format!("{} exited {}", Name, Code),
					);
				},
			}
		},

		Err(Cause) => {
			Report::Warn(
				&At.display().to_string(),
				Word::Repository,
				&format!("{}: {}", Name, Cause),
			);
		},
	}
}

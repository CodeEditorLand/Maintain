//! # Repository::Save: add, commit, push and pull every repository
//!
//! ## What this is
//!
//! One sweep over the tree's repositories: stage every change, commit it
//! with the caller's `git ecommit` alias when that exists, push, then pull.
//!
//! ## Why it exists
//!
//! The tree is a set of repositories that are edited together, and a change
//! that lands in one checkout but not in the next is a half-saved tree. The
//! sweep is one verb so the order - add, commit, push, pull - is decided
//! once, and a repository that fails is reported and skipped rather than
//! ending the pass.
//!
//! `git ecommit` is the caller's convenience alias, not a git builtin. It is
//! detected once, before the sweep, so a machine without it degrades to
//! add/push/pull with one warning instead of one warning per repository.
//!
//! ## What it refuses
//!
//! - A missing alias as a failure: the commit step is skipped, and the rest of
//!   the sweep still runs.
//! - A failure that ends the sweep: a repository whose push is rejected is
//!   reported and the next repository is still saved.
//! - A write on `--DryRun`: the repository list is printed and nothing runs.
//! - A guessed repository: the list comes from `Repository::Tree`, so the sweep
//!   and `repository status` see the same tree.
//!
//! Implementation detail: `Has`, `Step`, `Ecommit` and `Word` are the
//! sweep's own, used only by `Fn`.

use std::path::Path;

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};

/// Save every repository of the tree.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Tree::Fn(LandRoot)?;

	let Ecommit = Ecommit(LandRoot);

	println!(
		"repository\tsave\t{}\trepositories\tecommit\t{}",
		Tree.len(),
		Ecommit
	);

	let mut Saved = 0usize;

	for Target in &Tree {
		println!("  repo\t{}", Target.Path.display());

		if DryRun {
			Saved += 1;

			continue;
		}

		Step(&Target.Path, &["add", "."], "add");

		if Ecommit {
			Step(&Target.Path, &["ecommit"], "ecommit");
		}

		Step(&Target.Path, &["push"], "push");

		Step(&Target.Path, &["pull"], "pull");

		Saved += 1;
	}

	println!("  done\t{}\tprocessed", Saved);

	Ok(())
}

/// Whether the caller's `git ecommit` alias or binary exists.
fn Ecommit(LandRoot:&Path) -> bool {
	if Has(LandRoot, "git", &["config", "--get", "alias.ecommit"]) {
		return true;
	}

	!crate::Runtime::Command::Version::Fn("git-ecommit", &["--version"])
		.is_empty()
}

/// Whether one command exits zero.
fn Has(Cwd:&Path, Program:&str, Args:&[&str]) -> bool {
	match Command::Run::Fn(Program, Args, Cwd) {
		Ok(Done) => Done.Code == 0,

		Err(_) => false,
	}
}

/// Run one git step in one repository, reporting a failure and continuing.
fn Step(At:&Path, Args:&[&str], Word:&str) {
	match Command::Run::Fn("git", Args, At) {
		Ok(Done) => {
			match Done.Code {
				0 => {},

				Code => {
					eprintln!(
						"  warn\t{}\t{}\texited {}",
						At.display(),
						Word,
						Code
					);
				},
			}
		},

		Err(Cause) => {
			eprintln!("  warn	{}	{}	{}", At.display(), Word, Cause);
		},
	}
}

//! # Repository::Default: the default branch every fork of ours declares
//!
//! ## What this is
//!
//! The `Default` operation: for every repository, the default branch GitHub
//! advertises set to one name - `Current` unless the caller says otherwise.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Default/Branch.sh`, which ran
//! `gh repo edit --default-branch "$Branch"` per repository. A fork's default
//! branch is what a clone checks out and what every link in the tree resolves
//! against, so a fork that still advertises its parent's `main` puts a reader
//! on the wrong branch. The local half of that discipline is
//! `Repository::Branch`; this is the remote half.
//!
//! ## What it refuses
//!
//! - A guessed slug: it comes from the `Source` remote, and a repository
//!   without one is reported and skipped.
//! - A silent skip: every repository is reported with its slug and outcome, and
//!   a failure does not stop the next one.
//! - A network call on `--DryRun`: the calls are printed and nothing runs.
//! - A second spawn site: every call goes through `Runtime::Command`.
//!
//! Schema index: `Default` declares the operation; its `gh` call is
//! `GitHub::API`.

use std::path::Path;

use ::Evidential::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

/// Point every repository's default branch at `Name`.
pub fn Fn(Root:&Path, Whole:bool, Name:&str, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Branch, &["default", Name]);

	let mut Done = 0usize;

	let mut Failed = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Repository::Handle::Fn(Target),
			Found,
			_,
			continue
		));

		let Slug =
			M!(Let_Some(crate::Repository::URL::Slug::Fn(&Handle), Slug, {
				Skipped += 1;

				Report::Detail(Word::Skip, &[&Target.Name, "no Source remote"]);

				continue;
			}));

		let Args = [
			"repo".to_string(),
			"edit".to_string(),
			"--repo".to_string(),
			Slug.clone(),
			"--default-branch".to_string(),
			Name.to_string(),
		];

		if DryRun {
			Done += 1;

			Report::Detail(
				Word::Plan,
				&[&Slug, &format!("would default to {}", Name)],
			);

			continue;
		}

		match crate::Repository::GitHub::API::Fn(&Args) {
			Ok(()) => {
				Done += 1;

				Report::Detail(Word::Branch, &[&Slug, Name]);
			},

			Err(Cause) => {
				Failed += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Branch,
					&format!("{}: {}", Slug, Cause),
				);
			},
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Done.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to set", "set"),
			&Failed.to_string(),
			"failed",
			&Skipped.to_string(),
			"skipped",
		],
	);

	Ok(())
}

//! # Repository::Upkeep::Settings::Default: the default branch every fork of ours declares
//!
//! ## Contract
//!
//! - `Fn(Root, Whole, Name, DryRun) -> Type<()>`: for every repository in
//!   `Scope::Fn`, resolves its `Source` slug (`URL::Slug::Fn`) and runs `gh
//!   repo edit --repo <slug> --default-branch <Name>` via `GitHub::API::Fn`, or
//!   on `DryRun` prints the plan.
//! - `MUST NOT` call GitHub on `DryRun` (mechanism: `if DryRun` returns before
//!   `GitHub::API::Fn`).
//! - Refuses a repository without a `Source` slug: reported as skipped
//!   (mechanism: `Let_Some` increments `Skipped`).
//! - Reports a failed `gh` call as a warning and continues to the next
//!   repository (mechanism: `match` on `GitHub::API::Fn`).
//! - `MUST` route every call through `Runtime::Command` (mechanism:
//!   `GitHub::API::Fn`).
//!
//! ## Limits
//!
//! - Does not infer the slug; it comes from the `Source` remote.
//! - Does not abort the sweep on failure.
//!
//! Because: a fork that still advertises its parent's `main` puts a reader on
//! the wrong branch, so the remote default branch must match the local one.

/// Point every repository's default branch at `Name`.
///
/// # Errors
///
/// Returns an error from `Scope::Fn`; per-repository `gh` failures are reported
/// as warnings.
pub fn Fn(Root:&Path, Whole:bool, Name:&str, DryRun:bool) -> Type<()> {

	let Tree = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Branch, &["default", Name]);

	let mut Done = 0usize;

	let mut Failed = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Repository::Read::Locate::Handle::Fn(Target),

			Found,

			_,

			continue
		));

		let Slug = M!(Let_Some(
			crate::Repository::RemoteAccess::Access::URL::Slug::Fn(&Handle),

			Slug,

			{
				Skipped += 1;

				Report::Detail(Word::Skip, &[&Target.Name, "no Source remote"]);

				continue;
			}
		));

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

		match crate::Repository::RemoteAccess::Access::GitHub::API::Fn(&Args) {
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

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

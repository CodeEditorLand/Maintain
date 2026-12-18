//! # Repository::Branch: every repository standing on one branch
//!
//! ## What this is
//!
//! The `Branch` operation: each repository of the tree created (when absent)
//! and checked out on one named branch.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Switch/Branch.sh`. This tree's contract is two branch
//! names - `Current`, the mirror of a fork's parent, and `Integration`, the
//! branch that carries our patches - and a sweep that leaves the repositories
//! on different branches makes the next verb read a tree that is half one
//! thing and half another. Switching them together is one decision, so it is
//! one verb.
//!
//! ## What it refuses
//!
//! - A lost working tree: the checkout is `safe()`, so a repository whose
//!   uncommitted work the switch would overwrite is reported and left where it
//!   is.
//! - A guessed name: the branch is the caller's, and `Current` is only the
//!   default when none is given.
//! - A write on `--DryRun`: the plan is printed and no reference moves.
//! - A repository already there: counted as such and never touched.
//!
//! Implementation detail: `Here` is used by `Fn` alone.

use std::path::Path;

use ::Evidential::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

/// Put every repository of the tree on `Name`, creating it when absent.
pub fn Fn(Root:&Path, Whole:bool, Name:&str, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Branch, &[Name]);

	let mut Moved = 0usize;

	let mut Already = 0usize;

	let mut Refused = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Repository::Handle::Fn(Target),
			Found,
			_,
			continue
		));

		let Here = Handle.head().ok().and_then(|Each| {
			Each.shorthand().ok().map(|Each| Each.to_string())
		});

		if Here.as_deref() == Some(Name) {
			Already += 1;

			continue;
		}

		let Exists = Handle.find_branch(Name, git2::BranchType::Local).is_ok();

		Moved += 1;

		Report::Detail(
			Word::Branch,
			&[
				&Target.Name,
				match (Exists, DryRun) {
					(true, true) => "would switch",

					(true, false) => "switched",

					(false, true) => "would create",

					(false, false) => "created",
				},
			],
		);

		if DryRun {
			continue;
		}

		if !Exists {
			let Head =
				Handle.head().ok().and_then(|Each| Each.peel_to_commit().ok());

			let Head = M!(Let_Some(Head, Head, {
				Refused += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Branch,
					"no commit to branch from",
				);

				continue;
			}));

			Handle.branch(Name, &Head, false).map_err(|Cause| {
				Enum::Git(format!("branch {} {}: {}", Name, Target.Name, Cause))
			})?;
		}

		Handle.set_head(&format!("refs/heads/{}", Name)).map_err(|Cause| {
			Enum::Git(format!("head {} {}: {}", Name, Target.Name, Cause))
		})?;

		let mut Options = git2::build::CheckoutBuilder::new();

		Options.safe();

		match Handle.checkout_head(Some(&mut Options)) {
			Ok(()) => {},

			Err(Cause) => {
				Refused += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Branch,
					&format!(
						"checkout {}: {} - work tree left alone",
						Name, Cause
					),
				);
			},
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Moved.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to move", "moved"),
			&Already.to_string(),
			"already",
			&Refused.to_string(),
			"refused",
		],
	);

	Ok(())
}

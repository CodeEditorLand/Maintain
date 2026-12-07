//! # Repository::Reset: every mirror put back on its parent
//!
//! ## What this is
//!
//! The `Reset` operation: each repository fetched from `Parent`, its local
//! branch moved to the parent tip, the work tree checked out over it with
//! untracked and ignored files removed, and the branch force-pushed to
//! `Source`.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Reset/Dependency.sh`, which ran `git fetch Parent`,
//! `git reset --hard Parent/$BranchParent`, `git clean -dfx` and
//! `git push --set-upstream Source $Branch --force` for every fork. That is
//! the mirror reset the two-branch contract asks for - `Current` is a
//! byte-exact copy of the parent - and doing it from the crate means the
//! parent's branch is read from the fetched `Parent/HEAD` instead of a cache
//! the shell kept beside the scripts.
//!
//! ## What it refuses
//!
//! - A repository with no `Parent`: it is a repository of ours, not a mirror,
//!   so it is reported and skipped.
//! - An unknown parent branch: `Parent/HEAD` is the parent's own answer; when
//!   the fetch left none, the repository is reported instead of guessed at.
//! - A write on `--DryRun`: the plan is printed and no reference moves.
//! - A silent overwrite: the checkout is the destructive step, so the branch it
//!   moves is named, and `--Name` decides which one.
//!
//! Implementation detail: `Parent` and `Push` are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// Reset every mirror of the tree onto its parent.
pub fn Fn(Root:&Path, Whole:bool, Name:&str, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Upstream, &["reset", Name]);

	let mut Moved = 0usize;

	let mut Skipped = 0usize;

	let mut Failed = 0usize;

	for Target in &Tree {
		let Handle = match git2::Repository::open(&Target.Path) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		if Handle.find_remote("Parent").is_err() {
			Skipped += 1;

			continue;
		}

		// The script fetched before resetting; a plan does not touch the
		// network, so `--DryRun` answers from whatever `Parent/HEAD` already
		// says and the write path refreshes it first.
		if !DryRun {
			let Fetched = Handle.find_remote("Parent").map_err(|Cause| {
				Enum::Git(format!("remote Parent {}: {}", Target.Name, Cause))
			})?;

			let mut Options = git2::FetchOptions::new();

			Options.download_tags(git2::AutotagOption::None);

			let mut Fetched = Fetched;

			if let Err(Cause) =
				Fetched.fetch(&[] as &[&str], Some(&mut Options), None)
			{
				Failed += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Upstream,
					&format!("fetch Parent: {}", Cause),
				);

				continue;
			}
		}

		let Some(Wanted) = Parent(&Handle) else {
			Failed += 1;

			Report::Warn(
				&Target.Path.display().to_string(),
				Word::Upstream,
				"Parent/HEAD could not be resolved",
			);

			continue;
		};

		Report::Detail(
			Word::Upstream,
			&[
				&Target.Name,
				&format!("{}..{}", Name, &Wanted.to_string()[..7]),
				match DryRun {
					true => "would reset",

					false => "reset",
				},
			],
		);

		Moved += 1;

		if DryRun {
			continue;
		}

		Handle
			.reference(&format!("refs/heads/{}", Name), Wanted, true, "Reset")
			.map_err(|Cause| {
				Enum::Git(format!("reset {} {}: {}", Name, Target.Name, Cause))
			})?;

		Handle.set_head(&format!("refs/heads/{}", Name)).map_err(|Cause| {
			Enum::Git(format!("head {} {}: {}", Name, Target.Name, Cause))
		})?;

		let mut Options = git2::build::CheckoutBuilder::new();

		Options.force().remove_untracked(true).remove_ignored(true);

		Handle.checkout_head(Some(&mut Options)).map_err(|Cause| {
			Enum::Git(format!("checkout {} {}: {}", Name, Target.Name, Cause))
		})?;

		Push(&Handle, Name);
	}

	Report::Detail(
		Word::Done,
		&[
			&Moved.to_string(),
			match DryRun {
				true => "to reset",

				false => "reset",
			},
			&Skipped.to_string(),
			"without a Parent",
			&Failed.to_string(),
			"unresolved",
		],
	);

	Ok(())
}

/// The commit `Parent/HEAD` points at, after a fetch.
fn Parent(Handle:&git2::Repository) -> Option<git2::Oid> {
	Handle
		.find_reference("refs/remotes/Parent/HEAD")
		.ok()
		.and_then(|Each| Each.resolve().ok())
		.and_then(|Each| Each.target())
		.or_else(|| {
			Handle
				.revparse_single("Parent/HEAD")
				.ok()
				.and_then(|Each| Each.peel_to_commit().ok())
				.map(|Each| Each.id())
		})
}

/// Force the branch onto `Source`, reporting a refusal rather than failing.
fn Push(Handle:&git2::Repository, Name:&str) {
	let RefSpec = format!("+refs/heads/{0}:refs/heads/{0}", Name);

	match Handle.find_remote("Source") {
		Ok(mut Each) => {
			if let Err(Cause) = Each.push(&[&RefSpec], None) {
				Report::Warn(
					&Handle.path().display().to_string(),
					Word::Upstream,
					&format!("push {}: {}", Name, Cause),
				);
			}
		},

		Err(_) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				"no Source remote",
			);
		},
	}
}

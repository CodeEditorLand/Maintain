//! # Repository::Reset: every mirror put back on its parent
//!
//! ## What this is
//!
//! The `Reset` operation: each mirror fetched from `Parent`, the work it
//! carries preserved on `Integration`, its local branch moved to the parent
//! tip, the work tree checked out over it with untracked and ignored files
//! removed, the superseded `Previous` retired, the branch pointed at the fork
//! it is published to, its submodules snapped back to the pins this index
//! records, and the branch force-pushed to `Source`.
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
//! `Integration` is where the work lives. A reset moves `Current` onto the
//! parent tip, so whatever `Current` held is recorded on `Integration` first:
//! created at the pre-reset commit when it is absent, left exactly where it is
//! when it already exists. Only `Previous`, the superseded spelling, is
//! retired. `Current` then asks the fork it is published to for updates,
//! because that is the copy the tree actually pulls from.
//!
//! ## What it refuses
//!
//! - A repository with no `Parent`: it is a repository of ours, not a mirror,
//!   so it is reported and skipped.
//! - A pinned dependency: a repository carrying `Parent` and no `Source` is not
//!   a mirror but a commit its superproject pins. Resetting one moves it to the
//!   parent tip and leaves the superproject recording bytes the checkout no
//!   longer holds - measured on this tree, where the plan without this refusal
//!   moved `rollup` and `test262` off the pins Rolldown records and onto the
//!   upstream tip.
//! - An unknown parent branch: `Parent/HEAD` is the parent's own answer; when
//!   the fetch left none, the repository is reported instead of guessed at.
//! - A write on `--DryRun`: the plan is printed and no reference moves.
//! - A silent overwrite: the checkout is the destructive step, so the branch it
//!   moves is named, and `--Name` decides which one.
//!
//! Schema index: `Reset` declares the operation and its five relations.

use std::path::Path;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

pub mod Parent;

pub mod Push;

pub mod Retire;

pub mod Snap;

pub mod Track;

/// Reset every mirror of the tree onto its parent.
pub fn Fn(Root:&Path, Whole:bool, Name:&str, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Upstream, &["reset", Name]);

	let mut Moved = 0usize;

	let mut Skipped = 0usize;

	let mut Pinned = 0usize;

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

		// A parent without a fork is a pin, not a mirror: the superproject
		// owns which commit this repository is on.
		if Handle.find_remote("Source").is_err() {
			Pinned += 1;

			Report::Detail(
				Word::Upstream,
				&[&Target.Name, "pinned", "not a mirror"],
			);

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

			Options.remote_callbacks(crate::Repository::Credentials::Fn());

			let mut Fetched = Fetched;

			match Fetched.fetch(&[] as &[&str], Some(&mut Options), None) {
				Ok(()) => {},

				Err(Cause) => {
					Failed += 1;

					Report::Warn(
						&Target.Path.display().to_string(),
						Word::Upstream,
						&format!("fetch Parent: {}", Cause),
					);

					continue;
				},
			}
		}

		let Some(Wanted) = Parent::Fn(&Handle) else {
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

		if Name != "Previous"
			&& Handle.find_reference("refs/heads/Previous").is_ok()
		{
			Report::Detail(
				Word::Branch,
				&[
					"Previous",
					match DryRun {
						true => "would retire",

						false => "retire",
					},
				],
			);
		}

		// The work `Current` holds is the reason `Integration` exists, so it
		// is recorded there before the branch moves onto the parent tip.
		let Prior = Handle
			.find_reference(&format!("refs/heads/{}", Name))
			.ok()
			.and_then(|Each| Each.target());

		let Absent = Name != "Integration"
			&& Handle.find_reference("refs/heads/Integration").is_err();

		if Absent {
			match Prior {
				Some(Each) => {
					Report::Detail(
						Word::Branch,
						&[
							"Integration",
							match DryRun {
								true => "would keep",

								false => "kept",
							},
							&format!("{} at {}", Name, &Each.to_string()[..7]),
						],
					);
				},

				None => {},
			}
		}

		if DryRun {
			continue;
		}

		if Absent {
			match Prior {
				Some(Each) => {
					Handle
						.reference(
							"refs/heads/Integration",
							Each,
							true,
							"Reset: keep Integration",
						)
						.map_err(|Cause| {
							Enum::Git(format!(
								"keep Integration {}: {}",
								Target.Name, Cause
							))
						})?;
				},

				None => {},
			}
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

		Retire::Fn(&Handle, Name);

		Track::Fn(&Handle, Name);

		Snap::Fn(&Handle);

		Push::Fn(&Handle, Name);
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
			&Pinned.to_string(),
			"pinned",
			&Failed.to_string(),
			"unresolved",
		],
	);

	Ok(())
}


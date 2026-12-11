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
//! Implementation detail: `Parent`, `Retire`, `Track`, `Snap`
//! and `Push` are used by `Fn` alone.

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

		Retire(&Handle, Name);

		Track(&Handle, Name);

		Snap(&Handle);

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
			&Pinned.to_string(),
			"pinned",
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

/// Retire the superseded `Previous`, locally and on `Source`.
fn Retire(Handle:&git2::Repository, Name:&str) {
	for Each in ["Previous"] {
		if Each == Name {
			continue;
		}

		match Handle.find_reference(&format!("refs/heads/{}", Each)) {
			Ok(mut Found) => match Found.delete() {
				Ok(()) => {
					Report::Detail(Word::Branch, &["retired", Each]);
				},

				Err(_) => {},
			},

			Err(_) => {},
		}

		// Only ask the fork to drop a branch it actually has: deleting an
		// absent ref is an error the caller would have to read as success.
		if Handle
			.find_reference(&format!("refs/remotes/Source/{}", Each))
			.is_err()
		{
			continue;
		}

		match Handle.find_remote("Source") {
			Ok(mut Found) => {
				let RefSpec = format!(":refs/heads/{}", Each);

				match Found.push(&[&RefSpec], None) {
					Ok(()) => {},

					Err(Cause) => {
						Report::Warn(
							&Handle.path().display().to_string(),
							Word::Branch,
							&format!("retire {} on Source: {}", Each, Cause),
						);
					},
				}
			},

			Err(_) => {},
		}
	}
}

/// Point `Name` at the fork branch it is now published as.
fn Track(Handle:&git2::Repository, Name:&str) {
	let mut Found = match Handle.find_branch(Name, git2::BranchType::Local) {
		Ok(Found) => Found,

		Err(_) => return,
	};

	let Upstream = format!("Source/{}", Name);

	match Found.set_upstream(Some(&Upstream)) {
		Ok(()) => Report::Detail(Word::Upstream, &[Name, "tracks", &Upstream]),

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&format!("track {}: {}", Upstream, Cause),
			)
		},
	}
}

/// Move every initialised submodule back to the pin this index records.
fn Snap(Handle:&git2::Repository) {
	let Each = match Handle.submodules() {
		Ok(Found) => Found,

		Err(_) => return,
	};

	for mut Found in Each {
		let Name = Found.name().unwrap_or("?").to_string();

		let Opened = match Found.open() {
			Ok(Child) => {
				Snap(&Child);

				true
			},

			Err(_) => false,
		};

		if !Opened {
			continue;
		}

		match Found.update(true, None) {
			Ok(()) => {},

			Err(Cause) => {
				Report::Warn(
					&Handle.path().display().to_string(),
					Word::Submodule,
					&format!("{}: {}", Name, Cause),
				);
			},
		}
	}
}

/// Force the branch onto `Source`, reporting a refusal rather than failing.
fn Push(Handle:&git2::Repository, Name:&str) {
	let RefSpec = format!("+refs/heads/{0}:refs/heads/{0}", Name);

	match Handle.find_remote("Source") {
		Ok(mut Each) => match Each.push(&[&RefSpec], None) {
			Ok(()) => {},

			Err(Cause) => {
				Report::Warn(
					&Handle.path().display().to_string(),
					Word::Upstream,
					&format!("push {}: {}", Name, Cause),
				);
			},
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

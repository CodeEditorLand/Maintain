//! # Repository::Upkeep::Commit::Reset: every mirror put back on its parent
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Whole:bool, Name:&str, DryRun:bool) -> Type<()>`: for
//!   every repository in `Scope::Fn`, fetch `Parent` (unless `DryRun`), move
//!   `Name` to the `Parent/HEAD` commit, record the pre-reset commit on
//!   `Integration` when absent, check the work tree out with untracked and
//!   ignored files removed, retire `Previous`, point `Name` at `Source/Name`,
//!   snap the submodules back to the pins the parent index records, and
//!   force-push `Name` to `Source`.
//! - `MUST` skip and count a repository with no `Parent` remote (mechanism:
//!   `find_remote("Parent").is_err()` -> `continue`).
//! - `MUST NOT` reset a repository carrying `Parent` and no `Source`; it is a
//!   pinned dependency, not a mirror, and is reported and counted (mechanism:
//!   `find_remote("Source").is_err()` -> `continue`).
//! - `MUST NOT` move a reference or check out when `DryRun` is true (mechanism:
//!   `if DryRun { continue; }` before the writes).
//! - Refuses an unresolved `Parent/HEAD` by warning and counting the repository
//!   (mechanism: `Let_Some` on `Parent::Fn`).
//! - Refuses a scope, reference, HEAD or checkout failure as `Enum::Git`
//!   (mechanism: `Result` via `map_err` and `?`); a failed fetch is warned and
//!   counted instead (mechanism: `match Fetched`).
//!
//! ## Limits
//!
//! - Does not move `Integration` when it already exists; it is left where it
//!   is, and only `Previous` is retired.
//! - Does not reset a repository whose handle cannot be opened; it is skipped
//!   silently.
//! - Does not create `Name`; it moves an existing local branch.
//! - Does not fetch on `DryRun`: the plan reads whatever `Parent/HEAD` already
//!   says.
//!
//! Because: `Current` is a byte-exact copy of its parent, so a reset is a
//! force-push rather than a merge, and the work `Current` held is recorded on
//! `Integration` before the branch moves.

pub mod Resolve;

pub mod Write;

/// Reset every mirror of the tree onto its parent.
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved, or as
/// `Enum::Git` when a reference, HEAD or checkout write fails for a mirror.
pub fn Fn(Root:&Path, Whole:bool, Name:&str, DryRun:bool) -> Type<()> {

	let Tree = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Upstream, &["reset", Name]);

	let mut Moved = 0usize;

	let mut Skipped = 0usize;

	let mut Pinned = 0usize;

	let mut Failed = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Repository::Read::Locate::Handle::Fn(Target),

			Found,

			_,

			continue
		));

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
			match crate::Repository::RemoteAccess::Access::Remote::Fetch::Fn(
				&Handle,

				"Parent",

				&[],

				git2::AutotagOption::None,
			) {
				Ok(()) => {},

				Err(Cause) => {
					Failed += 1;

					Report::Warn(
						&Target.Path.display().to_string(),

						Word::Upstream,

						&Cause,
					);

					continue;
				},
			}
		}

		let Wanted = M!(Let_Some(Resolve::Parent::Fn(&Handle), Wanted, {
			Failed += 1;

			Report::Warn(
				&Target.Path.display().to_string(),

				Word::Upstream,

				"Parent/HEAD could not be resolved",
			);

			continue;
		}));

		Report::Detail(
			Word::Upstream,

			&[
				&Target.Name,

				&format!(
					"{}..{}",

					Name,

					&crate::Repository::Read::Walk::Short::Fn(Wanted)
				),

				crate::Runtime::Report::Phase::Fn(
					DryRun,

					"would reset",

					"reset",
				),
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

					crate::Runtime::Report::Phase::Fn(
						DryRun,

						"would retire",

						"retire",
					),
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

							crate::Runtime::Report::Phase::Fn(
								DryRun,

								"would keep",

								"kept",
							),

							&format!(
								"{} at {}",

								Name,

								&crate::Repository::Read::Walk::Short::Fn(Each)
							),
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

		Write::Retire::Fn(&Handle, Name);

		Write::Track::Fn(&Handle, Name);

		Resolve::Snap::Fn(&Handle);

		Write::Push::Fn(&Handle, Name);
	}

	Report::Detail(
		Word::Done,

		&[
			&Moved.to_string(),

			crate::Runtime::Report::Phase::Fn(DryRun, "to reset", "reset"),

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

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

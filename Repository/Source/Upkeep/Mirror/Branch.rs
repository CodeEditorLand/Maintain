//! # Repository::Upkeep::Mirror::Branch: every repository standing on one branch
//!
//! ## Contract
//!
//! - `Fn(Root, Whole, Name, DryRun) -> Type<()>`: for every repository in
//!   `Scope::Fn`, creates local branch `Name` from `HEAD` when absent and
//!   checks it out safely; reports moved, already and refused counts.
//! - `MUST` use a safe checkout so uncommitted work the switch would overwrite
//!   is not discarded (mechanism: `CheckoutBuilder::safe` + `Report::Warn`).
//! - `MUST NOT` move a reference when `DryRun` is true (mechanism: `if DryRun {
//!   continue; }`).
//! - Refuses a branch with no commit to branch from (mechanism:
//!   `Let_Some(Head)` increments `Refused` and warns).
//! - Counts a repository already on `Name` as already and never touches it
//!   (mechanism: `Here.as_deref() == Some(Name)`).
//!
//! ## Limits
//!
//! - Does not choose a default branch name; `Name` is the caller's.
//! - Does not create a branch from a chosen start commit; it uses `HEAD`.
//! - Does not roll back `set_head` when the safe checkout refuses; `HEAD` has
//!   already moved to `Name`.
//! - Does not report a repository whose handle cannot be opened; it is skipped
//!   (mechanism: `continue` on `Handle::Fn` error).
//!
//! Because: a sweep that leaves repositories on different branches makes the
//! next verb read a tree that is half one thing and half another.

/// Put every repository of the tree on `Name`, creating it when absent.
///
/// # Errors
///
/// Returns an error from `Scope::Fn`, or `Enum::Git` when a branch or head
/// reference cannot be created or set.
pub fn Fn(
	Root: &Path,

	Whole: bool,

	Name: &str,

	DryRun: bool,
) -> ErrorResultType<()> {
	let Tree = crate::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Branch, &[Name]);

	let mut Moved = 0usize;

	let mut Already = 0usize;

	let mut Refused = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Read::Locate::Handle::Fn(Target),
			Found,
			_,
			continue
		));

		if Handle
			.head()
			.ok()
			.and_then(|Each| Each.shorthand().ok().map(|Each| Each.to_string()))
			.as_deref()
			== Some(Name)
		{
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

			Handle
				.branch(
					Name,
					&M!(Let_Some(Head, Head, {
						Refused += 1;

						Report::Warn(
							&Target.Path.display().to_string(),
							Word::Branch,
							"no commit to branch from",
						);

						continue;
					})),
					false,
				)
				.map_err(|Cause| {
					RuntimeErrorEnum::Git(format!(
						"branch {} {}: {}",
						Name, Target.Name, Cause
					))
				})?;
		}

		Handle.set_head(&format!("refs/heads/{}", Name)).map_err(|Cause| {
			RuntimeErrorEnum::Git(format!(
				"head {} {}: {}",
				Name, Target.Name, Cause
			))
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
			::Runtime::Report::Phase::Fn(DryRun, "to move", "moved"),
			&Already.to_string(),
			"already",
			&Refused.to_string(),
			"refused",
		],
	);

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Report;

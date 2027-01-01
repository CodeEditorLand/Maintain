//! # Repository::Read::State::Status: every path one repository reports as different
//!
//! ## Contract
//!
//! - `Fn(Target:&Repository::RepositoryRepository) ->
//!   Type<Vec<Change::StateChange>>`: return every tracked, untracked and
//!   conflicted path of one repository with exactly one kind, sorted by path.
//! - `MUST` exclude ignored paths and recurse untracked directories instead of
//!   collapsing them (mechanism: `StatusOptions` flags).
//! - `MUST` give each path exactly one kind (mechanism: `Classify::Fn`).
//! - `MUST` return the changes sorted by path, not in libgit2's order
//!   (mechanism: `sort_by` on `Path`).
//! - Refuses a handle-open or status-list failure as `Enum::Git` (mechanism:
//!   `Result` via `?` and `map_err`).
//!
//! ## Limits
//!
//! - Does not report a path that is not valid UTF-8; the entry is skipped
//!   (mechanism: `let Ok(At) = Each.path() else { continue; }`).
//! - Does not stage or modify anything; it only reads the status list.
//!
//! Because: libgit2 reports a change as a bitmask, so one fixed priority
//! makes the single kind a report prints the same on every machine.
//!
//! Cohesive mechanism: `Fn` and `Classify::Fn` share the one status
//! classification; `Classify::Fn` is called only by `Fn`.

pub mod Classify {
	//! # Repository::Read::State::Status::Classify: one class per status bitmask
	//!
	//! ## Contract
	//!
	//! - `Fn(Bits:git2::Status) -> Kind::ChangeKindEnum`: return the first
	//!   matching class in the priority order conflicted, renamed, deleted,
	//!   added, untracked, modified.
	//! - `MUST` return exactly one kind for every bitmask (mechanism:
	//!   exhaustive `match` with a `_` arm).
	//!
	//! ## Limits
	//!
	//! - Does not distinguish staged from unstaged within a class; both map to
	//!   one kind.
	//! - Does not report a type change as its own kind; it falls to `Modified`.

	/// Decide which single class a status bitmask reports.
	pub fn Fn(Bits: git2::Status) -> Kind::ChangeKindEnum {
		match Bits {
			_ if Bits.contains(git2::Status::CONFLICTED) => {
				Kind::ChangeKindEnum::Conflicted
			},

			_ if Bits.intersects(
				git2::Status::INDEX_RENAMED | git2::Status::WT_RENAMED,
			) =>
			{
				Kind::ChangeKindEnum::Renamed
			},

			_ if Bits.intersects(
				git2::Status::INDEX_DELETED | git2::Status::WT_DELETED,
			) =>
			{
				Kind::ChangeKindEnum::Deleted
			},

			_ if Bits.contains(git2::Status::INDEX_NEW) => {
				Kind::ChangeKindEnum::Added
			},

			_ if Bits.contains(git2::Status::WT_NEW) => {
				Kind::ChangeKindEnum::Untracked
			},

			_ => Kind::ChangeKindEnum::Modified,
		}
	}

	use crate::Read::State::Change::Kind;
}

/// Collect every change one repository reports, sorted by path.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository handle cannot be opened or the
/// status list cannot be read.
pub fn Fn(
	Target: &crate::RepositoryRepository,
) -> ErrorResultType<Vec<crate::Read::State::Change::StateChange>> {
	let Handle = crate::Read::Locate::Handle::Fn(Target)?;

	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"status {}: {}",
			Target.Path.display(),
			Cause
		))
	})?;

	let mut Changes: Vec<crate::Read::State::Change::StateChange> = Vec::new();

	for Each in Listed.iter() {
		let Ok(At) = Each.path() else {
			continue;
		};

		Changes.push(crate::Read::State::Change::StateChange {
			Kind: Classify::Fn(Each.status()),
			Path: PathBuf::from(At),
		});
	}

	Changes.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Changes)
}

use std::path::PathBuf;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

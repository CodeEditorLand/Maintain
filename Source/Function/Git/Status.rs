//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Status.rs
//=============================================================================//
// Module: Status
//
// Brief Description: Every path one repository reports as different.
//
// WHY THIS EXISTS:
// ================
//
// libgit2 reports a change as a bitmask: a path can be staged and then
// edited again, so two bits describe one file. A report needs one answer
// per path, and that answer has to be the same every run. This module makes
// the choice once, in a fixed order, so `status` cannot print `modified` on
// one machine and `added` on another.
//
// WHAT IT REFUSES:
// ================
//
// - Ignored paths: a report is about work in progress, not about build
//   output, so ignored files are excluded and untracked directories are
//   recursed instead of collapsed.
// - A second bit: the first matching class wins, so a path appears once.
// - An order from libgit2: the result is sorted by path, because the object
//   store decides the raw order.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::{
	Error::{Error, Result},
	Git::{
		Change::{Change, Kind::Kind},
		Repository::Repository,
	},
};

/// Collect every change one repository reports, sorted by path.
pub fn Fn(Target:&Repository) -> Result<Vec<Change>> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Error::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		Error::Git(format!("status {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Changes:Vec<Change> = Vec::new();

	for Each in Listed.iter() {
		let Ok(At) = Each.path() else {
			continue;
		};

		Changes.push(Change {
			Path: PathBuf::from(At),
			Kind: Classify(Each.status()),
		});
	}

	Changes.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Changes)
}

/// Decide which single class a status bitmask reports.
fn Classify(Bits:git2::Status) -> Kind {
	if Bits.contains(git2::Status::CONFLICTED) {
		return Kind::Conflicted;
	}

	if Bits.intersects(
		git2::Status::INDEX_RENAMED | git2::Status::WT_RENAMED,
	) {
		return Kind::Renamed;
	}

	if Bits.intersects(
		git2::Status::INDEX_DELETED | git2::Status::WT_DELETED,
	) {
		return Kind::Deleted;
	}

	if Bits.contains(git2::Status::INDEX_NEW) {
		return Kind::Added;
	}

	if Bits.contains(git2::Status::WT_NEW) {
		return Kind::Untracked;
	}

	Kind::Modified
}

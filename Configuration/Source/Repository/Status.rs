//! # Repository::Status: every path one repository reports as different
//!
//! ## What this is
//!
//! The `status` query: every tracked, untracked and conflicted path of one
//! repository, each with exactly one kind, sorted by path.
//!
//! ## Why it exists
//!
//! libgit2 reports a change as a bitmask: a path can be staged and then
//! edited again, so two bits describe one file. A report needs one answer
//! per path, and that answer has to be the same every run. This module
//! makes the choice once, in a fixed order, so `Status` cannot print
//! `modified` on one machine and `added` on another.
//!
//! ## What it refuses
//!
//! - Ignored paths: a report is about work in progress, not about build output,
//!   so ignored files are excluded and untracked directories are recursed
//!   instead of collapsed.
//! - A second bit: the first matching class wins, so a path appears once.
//! - An order from libgit2: the result is sorted by path, because the object
//!   store decides the raw order.
//!
//! Schema index: `Status` declares the query and its one relation.

use std::path::PathBuf;

use crate::{
	Repository::Change::Kind,
	Runtime::Error::{Enum, Result::Type},
};

pub mod Classify {

	//! # Repository::Status::Classify: one class per status bitmask
	//!
	//! ## What this is
	//!
	//! The fixed priority that turns libgit2's bitmask into the single kind a
	//! report prints: conflicted, renamed, deleted, added, untracked, then
	//! modified.
	//!
	//! ## Why it exists
	//!
	//! A path can be staged and then edited again, so two bits describe one
	//! file. A report needs one answer per path, and the answer has to be the
	//! same every run; the priority is the answer, and it lives in one place.
	//!
	//! ## What it refuses
	//!
	//! - A second bit: the first matching guard wins, so a path appears once.
	//! - A raw order from libgit2: the guards name the order, not the object
	//!   store.
	//!
	//! Implementation detail: `Fn` is the only function here.

	use crate::Repository::Change::Kind;

	/// Decide which single class a status bitmask reports.
	pub fn Fn(Bits:git2::Status) -> Kind::Enum {
		match Bits {
			_ if Bits.contains(git2::Status::CONFLICTED) => {
				Kind::Enum::Conflicted
			},

			_ if Bits.intersects(
				git2::Status::INDEX_RENAMED | git2::Status::WT_RENAMED,
			) =>
			{
				Kind::Enum::Renamed
			},

			_ if Bits.intersects(
				git2::Status::INDEX_DELETED | git2::Status::WT_DELETED,
			) =>
			{
				Kind::Enum::Deleted
			},

			_ if Bits.contains(git2::Status::INDEX_NEW) => Kind::Enum::Added,

			_ if Bits.contains(git2::Status::WT_NEW) => Kind::Enum::Untracked,

			_ => Kind::Enum::Modified,
		}
	}
}

/// Collect every change one repository reports, sorted by path.
pub fn Fn(
	Target:&crate::Repository::Struct,
) -> Type<Vec<crate::Repository::Change::Struct>> {
	let Handle = crate::Repository::Handle::Fn(Target)?;

	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		Enum::Git(format!("status {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Changes:Vec<crate::Repository::Change::Struct> = Vec::new();

	for Each in Listed.iter() {
		let Ok(At) = Each.path() else {
			continue;
		};

		Changes.push(crate::Repository::Change::Struct {
			Path:PathBuf::from(At),
			Kind:Classify::Fn(Each.status()),
		});
	}

	Changes.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Changes)
}

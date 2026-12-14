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
//! - A raw order from libgit2: the guards name the order, not the object store.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Repository::Change::Kind;

/// Decide which single class a status bitmask reports.
pub fn Fn(Bits:git2::Status) -> Kind::Enum {
	match Bits {
		_ if Bits.contains(git2::Status::CONFLICTED) => Kind::Enum::Conflicted,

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

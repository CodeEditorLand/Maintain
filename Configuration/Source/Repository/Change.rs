//! # Repository::Change: one path a repository reports as different
//!
//! ## What this is
//!
//! A path that differs, paired with the one kind of difference it carries.
//!
//! ## Why it exists
//!
//! A report is a list of paths, and every one of them needs the same two
//! facts: where it is, and what kind of difference it carries. Keeping the
//! kind beside the path means a caller never matches a bare path against a
//! second list, and the closed set of kinds is the only vocabulary a
//! report can print.
//!
//! ## What it refuses
//!
//! - An absolute path: the path is relative to the work tree, so one report
//!   reads the same whichever directory the verb was started from.
//! - A bitmask: libgit2 describes a path with several bits at once, and a
//!   report needs one answer, so the choice is made before the value exists.
//! - A message: a change is data, and the verb that prints it owns the wording.

use std::path::PathBuf;

pub mod Kind {

	//! # Repository::Change::Kind: the closed set of differences a path carries
	//!
	//! ## What this is
	//!
	//! The six words a report can use for a changed path: added, modified,
	//! deleted, renamed, untracked and conflicted.
	//!
	//! ## Why it exists
	//!
	//! libgit2 reports a change as a bitmask: a path that was staged and then
	//! edited again sets two bits at once. A report needs one word per path,
	//! and that word has to mean the same thing on every machine, so the set is
	//! closed here and the choice between overlapping bits is made once, in
	//! `Status`.
	//!
	//! ## What it refuses
	//!
	//! - A string: a kind is a variant, so a verb cannot print a spelling the
	//!   set does not contain.
	//! - A second kind for the index and the work tree: `Modified` covers a
	//!   path that differs in either, because a person reads one answer.
	//! - An ignored kind: build output is not work in progress, so it never
	//!   reaches this set.

	/// Which kind of difference a path carries.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Enum {
		/// Staged for the first time.
		Added,

		/// Changed since the last commit.
		Modified,

		/// Removed from the index or the work tree.
		Deleted,

		/// Moved to another path.
		Renamed,

		/// Present in the work tree and never added.
		Untracked,

		/// Left unresolved by a merge.
		Conflicted,
	}
}

/// One path a repository reports as different.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The path, relative to the work tree.
	pub Path:PathBuf,

	/// Which kind of difference the path carries.
	pub Kind:Kind::Enum,
}

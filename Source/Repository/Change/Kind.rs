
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

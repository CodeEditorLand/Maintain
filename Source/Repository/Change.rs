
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
//!   report needs one answer, so the choice is made before the value
//!   exists.
//! - A message: a change is data, and the verb that prints it owns the
//!   wording.

use std::path::PathBuf;

pub mod Kind;

/// One path a repository reports as different.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The path, relative to the work tree.
	pub Path:PathBuf,

	/// Which kind of difference the path carries.
	pub Kind:Kind::Enum,
}

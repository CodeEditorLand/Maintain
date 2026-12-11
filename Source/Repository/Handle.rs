//! # Repository::Handle: the one open of a repository's work tree
//!
//! ## What this is
//!
//! The libgit2 handle for one `Repository::Struct`, with the one error a
//! failed open reports.
//!
//! ## Why it exists
//!
//! Eighteen verbs opened the work tree with the same three lines and the
//! same message. One definition means the spelling of an open failure is
//! decided here, and a verb that cannot open a repository cannot invent a
//! second wording.
//!
//! ## What it refuses
//!
//! - A discovery: the caller already holds the work tree, so this is an
//!   open, not a walk up from a directory.
//! - A swallowed cause: the libgit2 error is kept in the message.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Runtime::Error::{Enum, Result::Type};

/// Open the work tree one repository value names.
pub fn Fn(Target:&crate::Repository::Struct) -> Type<git2::Repository> {
	git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})
}

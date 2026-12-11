//! # Repository::Open: find the repository that owns a directory
//!
//! ## What this is
//!
//! Discovery: walk up from a path until a work tree is found, and return
//! that work tree as a value.
//!
//! ## Why it exists
//!
//! A verb is handed a path a person typed, and libgit2 wants a repository
//! handle. Discovery is the step between them, so a verb behaves the same
//! from the root of the tree and from a directory six levels inside it.
//!
//! ## What it refuses
//!
//! - The `.git` directory: the address is the work tree, because that is what a
//!   person edits and what every later path is relative to.
//! - A working-directory guess: the caller says where to look.
//! - A borrowed handle: the result is a value, so a walk can collect it and a
//!   verb can re-open it later.
//!
//! Schema index: `Open` declares the discovery and its two relations.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

pub mod Name;

pub mod Toplevel;

/// Discover the repository that owns `From`.
pub fn Fn(From:&Path) -> Type<crate::Repository::Struct> {
	let Handle = git2::Repository::discover(From).map_err(|Cause| {
		Enum::Git(format!("discover {}: {}", From.display(), Cause))
	})?;

	Toplevel::Fn(&Handle)
}


//! # Repository::Open::Toplevel: the work tree of an open repository
//!
//! ## What this is
//!
//! The value every verb addresses a repository by: the canonical work tree,
//! never the `.git` directory, with the name a report prints.
//!
//! ## Why it exists
//!
//! Discovery hands back a libgit2 handle; a verb needs a path it can reopen
//! later. Canonicalising here means two spellings of the same directory
//! compare equal in a walk's seen-set, and a bare repository is refused
//! before any later step assumes a work tree.
//!
//! ## What it refuses
//!
//! - A bare repository: refused, because every verb here edits a work tree.
//! - A non-canonical path: canonicalised, so a symlink cannot make one
//!   repository look like two.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Runtime::Error::{Enum, Result::Type};

/// The work tree of an open repository, never the `.git` directory.
pub fn Fn(Handle:&git2::Repository) -> Type<crate::Repository::Struct> {
	let Work = Handle.workdir().ok_or_else(|| {
		Enum::Refused("a bare repository has no work tree".to_string())
	})?;

	let Root = Work.canonicalize().map_err(Enum::IO)?;

	Ok(crate::Repository::Struct {
		Name:super::Name::Fn(&Root),
		Path:Root,
	})
}

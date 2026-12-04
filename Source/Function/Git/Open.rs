//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Open.rs
//=============================================================================//
// Module: Open
//
// Brief Description: Find the repository that owns a directory.
//
// WHY THIS EXISTS:
// ================
//
// A verb is handed a path a person typed, and libgit2 wants a repository
// handle. Discovery is the step between them: it walks up until it finds a
// work tree, so a verb behaves the same from the root of the tree and from
// a directory six levels inside it.
//
// WHAT IT REFUSES:
// ================
//
// - The `.git` directory: the address is the work tree, because that is
//   what a person edits and what every later path is relative to.
// - A working-directory guess: the caller says where to look.
// - A borrowed handle: the result is a value, so a walk can collect it and
//   a verb can re-open it later.
//=============================================================================//

use std::path::Path;

use crate::Interface::{
	Error::{Error, Result},
	Git::Repository::Repository,
};

/// Discover the repository that owns `From`.
pub fn Discover(From:&Path) -> Result<Repository> {
	let Handle = git2::Repository::discover(From).map_err(|Cause| {
		Error::Git(format!("discover {}: {}", From.display(), Cause))
	})?;

	Toplevel(&Handle)
}

/// The work tree of an open repository, never the `.git` directory.
pub fn Toplevel(Handle:&git2::Repository) -> Result<Repository> {
	let Work = Handle.workdir().ok_or_else(|| {
		Error::Refused("a bare repository has no work tree".to_string())
	})?;

	let Root = Work.canonicalize().map_err(Error::Io)?;

	Ok(Repository {
		Name: Name(&Root),
		Path: Root,
	})
}

/// The directory name a report prints for a work tree.
fn Name(At:&Path) -> String {
	At.file_name()
		.map(|Part| Part.to_string_lossy().into_owned())
		.unwrap_or_else(|| At.display().to_string())
}

//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Git/Repository.rs
//=============================================================================//
// Module: Repository
//
// Brief Description: One git repository, named by its work tree.
//
// WHY THIS EXISTS:
// ================
//
// Every repository verb needs the same two facts before it can act: where
// the work tree is, and what a person calls it in a report. libgit2 hands
// back a handle that borrows the repository it was opened from, so a walk
// cannot keep one; this value is the address a verb re-opens, which is why
// the path is the work tree and never the `.git` directory.
//
// WHAT IT REFUSES:
// ================
//
// - A `.git` path: a repository is addressed by what a person edits.
// - A borrowed handle: the value outlives every `git2::Repository` opened
//   from it.
// - A relative path: the path is resolved, so two spellings of one tree
//   compare equal and a cycle is caught.
//=============================================================================//

use std::path::PathBuf;

/// The work tree of one repository and the name a report prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
	/// The resolved work tree, never the `.git` directory.
	pub Path:PathBuf,

	/// The directory name of the work tree.
	pub Name:String,
}

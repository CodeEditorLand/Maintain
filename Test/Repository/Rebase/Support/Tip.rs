//! # Test::Repository::Rebase::Support::Tip: The commit one local branch names.

/// The commit one local branch names.
pub(crate) fn Fn(Handle:&git2::Repository, Name:&str) -> git2::Oid {

	Handle
		.find_branch(Name, git2::BranchType::Local)
		.expect("branch")
		.get()
		.peel_to_commit()
		.expect("commit")
		.id()
}

use std::{
	fs,
	path::{Path, PathBuf},
};

//! # Repository::Upkeep::Mirror::Rebase::Resolve::Tip: The commit one local branch names.

/// The commit one local branch names.
pub(crate) fn Fn(Handle:&git2::Repository, Name:&str) -> Option<git2::Oid> {
	Handle
		.find_branch(Name, git2::BranchType::Local)
		.ok()
		.and_then(|Each| Each.get().peel_to_commit().ok())
		.map(|Each| Each.id())
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;

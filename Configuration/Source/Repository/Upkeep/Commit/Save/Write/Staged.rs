//! # Repository::Upkeep::Commit::Save::Write::Staged: Every path the index reports as staged, sorted and deduplicated.

/// Every path the index reports as staged, sorted and deduplicated.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	Target:&crate::Repository::Struct,
) -> Type<Vec<String>> {
	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(false)
		.include_ignored(false)
		.recurse_untracked_dirs(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		Enum::Git(format!("status {}: {}", Target.Path.display(), Cause))
	})?;

	let Staged = git2::Status::INDEX_NEW
		| git2::Status::INDEX_MODIFIED
		| git2::Status::INDEX_DELETED
		| git2::Status::INDEX_RENAMED
		| git2::Status::INDEX_TYPECHANGE;

	let mut Paths:Vec<String> = Listed
		.iter()
		.filter(|Each| Each.status().intersects(Staged))
		.filter_map(|Each| Each.path().ok().map(|At| At.to_string()))
		.collect();

	Paths.sort();

	Paths.dedup();

	Ok(Paths)
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;

//! # Repository::Upkeep::Commit::Save::Write::Staged: Every path the index reports as staged, sorted and deduplicated.

/// Every path the index reports as staged, sorted and deduplicated.
pub fn Fn(
	Handle:&git2::Repository,

	Target:&crate::RepositoryRepository,
) -> ErrorResultType<Vec<String>> {
	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(false)
		.include_ignored(false)
		.recurse_untracked_dirs(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("status {}: {}", Target.Path.display(), Cause))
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

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

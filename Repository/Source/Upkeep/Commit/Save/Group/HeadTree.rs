//! # Repository::Upkeep::Commit::Save::Group::HeadTree: The tree of the repository's HEAD commit.

/// The tree of the repository's HEAD commit.
///
/// Returns `Enum::Git` when HEAD has no tree.
pub fn Fn(Handle:&git2::Repository) -> ErrorResultType<git2::Tree<'_>> {

	Handle
		.head()
		.ok()
		.and_then(|Each| Each.peel_to_tree().ok())
		.ok_or_else(|| RuntimeErrorEnum::Git("HEAD has no tree".to_string()))
}

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

//! # Repository::Upkeep::Commit::Save::Group::HeadTree: The tree of the repository's HEAD commit.

/// The tree of the repository's HEAD commit.
///
/// Returns `Enum::Git` when HEAD has no tree.
pub(crate) fn Fn(Handle:&git2::Repository) -> Type<git2::Tree<'_>> {
	Handle
		.head()
		.ok()
		.and_then(|Each| Each.peel_to_tree().ok())
		.ok_or_else(|| Enum::Git("HEAD has no tree".to_string()))
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;

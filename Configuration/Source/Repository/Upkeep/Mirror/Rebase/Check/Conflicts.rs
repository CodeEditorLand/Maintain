//! # Repository::Upkeep::Mirror::Rebase::Check::Conflicts: How many paths the index reports as conflicted.

/// How many paths the index reports as conflicted.
pub(crate) fn Fn(Index:&git2::Index) -> usize {
	Index.conflicts().map(|Each| Each.flatten().count()).unwrap_or(0)
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;

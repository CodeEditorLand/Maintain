//! # Repository::Upkeep::Mirror::Rebase::Resolve::Here: The branch the repository's head names, or `None` when it names none.

/// The branch the repository's head names, or `None` when it names none.
pub(crate) fn Fn(Handle:&git2::Repository) -> Option<String> {
	Handle
		.head()
		.ok()
		.and_then(|Each| Each.shorthand().ok().map(str::to_string))
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;

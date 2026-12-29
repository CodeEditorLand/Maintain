//! # Repository::Gitlink::Declare::Module::Link::Branch: The branch a missing section should carry, when the child is on one.

/// The branch a missing section should carry, when the child is on one.
pub(crate) fn Fn(At:&Path, Path:&str) -> Option<String> {
	git2::Repository::open(At.join(Path))
		.ok()?
		.head()
		.ok()?
		.shorthand()
		.ok()
		.map(str::to_string)
}

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Pool,
	Report,
};

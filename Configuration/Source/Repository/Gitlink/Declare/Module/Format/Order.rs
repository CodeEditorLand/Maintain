//! # Repository::Gitlink::Declare::Module::Format::Order: Where a key sorts: `path`, `url`, `ignore`, `branch`, then everything else

/// Where a key sorts: `path`, `url`, `ignore`, `branch`, then everything else
/// by name.
pub(crate) fn Fn(Key:&str) -> (u8, String) {
	(
		match Key {
			"path" => 0,

			"url" => 1,

			"ignore" => 2,

			"branch" => 3,

			_ => 4,
		},
		Key.to_string(),
	)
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

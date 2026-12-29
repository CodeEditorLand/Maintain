//! # Repository::Upkeep::Commit::Save::Group::Label: The directory a commit names, or the repository root.

/// The directory a commit names, or the repository root.
pub(crate) fn Fn(Directory:&str) -> &str {
	match Directory.is_empty() {
		true => "(repository root)",

		false => Directory,
	}
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;

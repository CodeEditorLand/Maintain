//! # Repository::Upkeep::Commit::Save::Group::Depth: How deep a directory sits, for the deepest-first order.

/// How deep a directory sits, for the deepest-first order.
pub(crate) fn Fn(Directory:&str) -> usize {
	match Directory.is_empty() {
		true => 0,

		false => Directory.matches('/').count() + 1,
	}
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;

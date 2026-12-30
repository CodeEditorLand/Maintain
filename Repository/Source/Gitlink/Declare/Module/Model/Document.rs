//! # Repository::Gitlink::Declare::Module::Model::Document: One `.gitmodules` file: its comments and its sections.

/// One `.gitmodules` file: its comments and its sections.
pub struct Struct {
	/// Comment lines before the first section.
	pub Prelude:Vec<String>,

	/// Sections in file order.
	pub Sections:Vec<super::Section::Struct>,
}

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::{Pool, Report};

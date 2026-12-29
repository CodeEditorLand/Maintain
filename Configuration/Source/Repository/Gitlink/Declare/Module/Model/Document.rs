//! # Repository::Gitlink::Declare::Module::Model::Document: One `.gitmodules` file: its comments and its sections.

/// One `.gitmodules` file: its comments and its sections.
pub(crate) struct Struct {
	/// Comment lines before the first section.
	pub(crate) Prelude:Vec<String>,

	/// Sections in file order.
	pub(crate) Sections:Vec<super::Section::Struct>,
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

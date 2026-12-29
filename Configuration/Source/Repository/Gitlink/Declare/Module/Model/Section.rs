//! # Repository::Gitlink::Declare::Module::Model::Section: One `[submodule "..."]` section, its own comments and the keys it carries.

/// One `[submodule "..."]` section, its own comments and the keys it carries.
pub(crate) struct Struct {
	/// The submodule name from the section header.
	pub(crate) Name:String,

	/// Comment lines attached to this section.
	pub(crate) Comments:Vec<String>,

	/// The `key = value` pairs in file order.
	pub(crate) Keys:Vec<(String, String)>,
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

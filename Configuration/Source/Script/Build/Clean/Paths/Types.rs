//! # Script::Build::Clean::Paths::Types: The TypeScript generated trees the clean step removes.

/// The TypeScript generated trees the clean step removes.
pub(crate) const Const:[&str; 1] = ["Element/Sky/Source/Function/Generated"];

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

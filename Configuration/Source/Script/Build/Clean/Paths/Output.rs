//! # Script::Build::Clean::Paths::Output: The compiled VS Code and Sky trees the clean step removes.

/// The compiled VS Code and Sky trees the clean step removes.
pub(crate) const Const:[&str; 2] = [
	"Element/Rest/Target/Microsoft/VSCode",
	"Element/Sky/Target/Static/Application/vs",
];

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

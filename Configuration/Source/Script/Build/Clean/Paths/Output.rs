//! # Script::Build::Clean::Paths::Output: The compiled VS Code and Sky trees the clean step removes.

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Walk::Entry::Struct as Entry,
};

/// The compiled VS Code and Sky trees the clean step removes.
pub(crate) const Const:[&str; 2] = [
	"Element/Rest/Target/Microsoft/VSCode",
	"Element/Sky/Target/Static/Application/vs",
];

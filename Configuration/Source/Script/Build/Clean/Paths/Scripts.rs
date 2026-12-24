//! # Script::Build::Clean::Paths::Scripts: The JavaScript codegen trees the clean step removes.

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Walk::Entry::Struct as Entry,
};

/// The JavaScript codegen trees the clean step removes.
pub(crate) const Const:[&str; 1] = ["Element/Wind/Configuration/Codegen"];

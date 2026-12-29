//! # Script::Build::Clean::Paths::Scripts: The JavaScript codegen trees the clean step removes.

/// The JavaScript codegen trees the clean step removes.
pub(crate) const Const:[&str; 1] = ["Element/Wind/Configuration/Codegen"];

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

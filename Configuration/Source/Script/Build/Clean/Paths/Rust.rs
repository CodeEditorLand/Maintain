//! # Script::Build::Clean::Paths::Rust: The Rust generated trees the clean step recreates.

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Walk::Entry::Struct as Entry,
};

/// The Rust generated trees the clean step recreates.
pub(crate) const Const:[&str; 3] = [

//! # Script::Build::Clean::Paths::Rust: The Rust generated trees the clean step recreates.

/// The Rust generated trees the clean step recreates.
pub(crate) const Const:[&str; 1] = [
	"Element/Mountain/Configuration/Source/IPC/Generated",
];

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Walk::Entry::Struct as Entry;

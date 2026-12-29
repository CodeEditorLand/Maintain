//! # Script::Build::Clean::Paths::Rust: The Rust generated trees the clean step recreates.

/// The Rust generated trees the clean step recreates.
pub(crate) const Const:[&str; 3] = [
	"Element/Mountain/Configuration/Source/IPC/Generated",
	"Element/Air/Configuration/Source/Vine/Generated",
	"Element/Grove/Configuration/Source/Protocol/Generated",
];

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

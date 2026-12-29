//! # Script::Release::Notarize::Setup::NonEmpty: The trimmed value when the optional string is present and non-empty.

/// The trimmed value when the optional string is present and non-empty.
pub(crate) fn Fn(Value:&Option<String>) -> Option<&str> {
	Value.as_deref().map(|Each| Each.trim()).filter(|Each| !Each.is_empty())
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command::{self, Output::Struct as Output};

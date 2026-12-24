//! # Test::Telemetry::Config::Patterns: The forbidden names, and whether the match folds case.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Walk::Entry::Struct as Entry,
};

/// The forbidden names, and whether the match folds case.
pub(crate) const Const:[(&str, bool); 6] = [

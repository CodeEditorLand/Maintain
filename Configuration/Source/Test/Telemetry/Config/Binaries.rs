//! # Test::Telemetry::Config::Binaries: The binaries a release build emits, by name and path.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Walk::Entry::Struct as Entry,
};

/// The binaries a release build emits, by name and path.
pub(crate) const Const:[(&str, &str); 6] = [

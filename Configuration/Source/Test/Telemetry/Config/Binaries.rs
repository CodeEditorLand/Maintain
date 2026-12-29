//! # Test::Telemetry::Config::Binaries: The binaries a release build emits, by name and path.

/// The binaries a release build emits, by name and path.
pub(crate) const Const:[(&str, &str); 6] = [
	("Mountain", "Element/Mountain/Target/release/Mountain"),
	("Air", "Element/Air/Target/release/Air"),
	("Rest", "Element/Rest/Target/release/Rest"),
	("Grove", "Element/Grove/Target/release/Grove"),
	("SideCar", "Element/SideCar/Target/release/SideCar"),
	("Download", "Element/SideCar/Target/release/Download"),
];

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

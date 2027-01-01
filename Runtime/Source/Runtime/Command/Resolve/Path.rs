//! # Runtime::Command::Resolve::Path::Fn: the full path of a bare program on PATH

/// The full path of `Program` when it is a bare name found on `PATH`.
pub fn Fn(Program: &str) -> Option<PathBuf> {
	Hosted::Environment::Toolchain::Search::Path(Program)
}

use std::path::PathBuf;

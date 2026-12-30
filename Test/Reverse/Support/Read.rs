//! # Test::Reverse::Support::Read: Read one file, failing loudly when it is absent.

/// Read one file, failing loudly when it is absent.
pub(crate) fn Fn(Path:&Path) -> String {
	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
}

use std::path::{Path, PathBuf};

use ::CodegenGenerator::Generator::Reverse as ReverseCodegen;
use DeriveReverse::Reverse;

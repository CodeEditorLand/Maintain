//! # Test::Reverse::Support::Read: Read one file, failing loudly when it is absent.

/// Read one file, failing loudly when it is absent.
pub(crate) fn Fn(Path:&Path) -> String {

	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{
	Codegen::Generator::Reverse as ReverseCodegen,
	Derive::Reverse,
};

//! # Test::RelayTable::Support::Read: Read one source file, failing loudly when it is absent.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::Relay;

/// Read one source file, failing loudly when it is absent.
pub(crate) fn Fn(Path:&Path) -> String {
	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
}

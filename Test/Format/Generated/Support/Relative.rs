//! # Test::Format::Generated::Support::Relative: One target's path, as the fixture names it.

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMaintain::Format::{
	Context::{Generated, Tree},
	Kind,
};

/// One target's path, as the fixture names it.
pub(crate) fn Fn(Root:&Path, At:&Path) -> String {
	At.strip_prefix(Root)
		.expect("every target is inside the fixture")
		.to_string_lossy()
		.replace('\\', "/")
}

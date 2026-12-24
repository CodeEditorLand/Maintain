//! # Test::Documentation::Documentation::Support::Scratch: A fresh scratch directory with a tree's `doc/` in place.

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMaintain::Documentation::{Header, Scope, Tree, Verify};

/// A fresh scratch directory with a tree's `doc/` in place.
pub(crate) fn Fn(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"maintain-{}-{}",
		Name,
		std::process::id()
	));

	let _ = fs::remove_dir_all(&At);

	fs::create_dir_all(At.join(Tree::Path).join("doc")).expect("scratch");

	At
}

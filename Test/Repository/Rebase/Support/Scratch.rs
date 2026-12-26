//! # Test::Repository::Rebase::Support::Scratch: A fresh scratch directory for one test.

/// A fresh scratch directory for one test.
pub(crate) fn Fn(Name:&str) -> PathBuf {

	let At = std::env::temp_dir().join(format!(
		"maintain-{}-{}",

		Name,

		std::process::id()
	));

	let _ = fs::remove_dir_all(&At);

	fs::create_dir_all(&At).expect("scratch");

	At
}

use std::{
	fs,
	path::{Path, PathBuf},
};

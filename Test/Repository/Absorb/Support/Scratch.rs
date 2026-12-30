//! # Test::Repository::Absorb::Support::Scratch: A fresh scratch directory for one test.

/// A fresh scratch directory for one test.
pub(crate) fn Fn(Name:&str) -> PathBuf {
	let At = TestSupport::Scratch::Dir::Fn("maintain", Name);

	At
}

use std::{
	fs,
	path::{Path, PathBuf},
};

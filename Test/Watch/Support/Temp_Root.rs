//! # Test::Watch::Support::Temp_Root: create a unique scratch root with a Target directory for watch tests.

/// Create a unique scratch root with a Target directory for watch tests.
pub(crate) fn Fn(Name: &str) -> PathBuf {
	let Base = TestSupport::Scratch::Unique_Dir::Fn("land-watch-integration", Name);

	std::fs::create_dir_all(Base.join("Target")).expect("temp target");

	Base
}

use std::path::PathBuf;

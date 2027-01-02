//! # Test::Watch::Support::Temp_Root: create a unique scratch root with a Target directory for watch tests.

/// Create a unique scratch root with a Target directory for watch tests.
pub(crate) fn Fn(Name: &str) -> PathBuf {
	let Base = TestSupport::Scratch::Dir::Fn(
		"land-watch-integration",
		&format!("{Name}-{}", Hosted::Time::Now_Nanos::Fn()),
	);

	std::fs::create_dir_all(Base.join("Target")).expect("temp target");

	Base
}

use std::path::PathBuf;

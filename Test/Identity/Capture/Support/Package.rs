//! # Test::Identity::Capture::Support::Package: The package the test runs in, as the build script states it.

/// The package the test runs in, as the build script states it.
pub(crate) fn Fn() -> std::path::PathBuf {

	std::env::current_dir().expect("the test has a working directory")
}

use std::cell::RefCell;

use Identity::{
	Capture,
	Configuration,
	Coverage,
	Dependency,
	Digest,
	Error,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
	Snapshot,
	Struct,
};

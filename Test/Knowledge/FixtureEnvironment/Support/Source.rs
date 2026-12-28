//! # Test::Knowledge::FixtureEnvironment::Support::Source: The pinned Editor source root the modules are relative to.

/// The pinned Editor source root the modules are relative to.
pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
}

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

//! # Test::Knowledge::FixtureEnvironment::Support::Store: The store the fixture is generated from.

/// The store the fixture is generated from.
pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Target/Knowledge.redb")
}

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;

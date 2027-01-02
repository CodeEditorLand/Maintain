//! # Test::Build::Verify::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {
	TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Verify;

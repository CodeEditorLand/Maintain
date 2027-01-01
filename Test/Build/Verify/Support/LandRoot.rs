//! # Test::Build::Verify::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Verify;

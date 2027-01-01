//! # Test::Build::Route::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::path::PathBuf;

//! # Contract::Tests::Support::Temp_Root: one scratch directory for a contract test

/// One scratch directory for a contract test.
pub(crate) fn Fn(Label: &str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("land-contract-test", Label)
}

use std::path::PathBuf;

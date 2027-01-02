//! # Test::Performance::Support::Temporary: unique scratch directory for performance tests

/// Create one unique scratch directory for a performance test.
pub(crate) fn Fn(Name: &str) -> std::path::PathBuf {
	TestSupport::Scratch::Unique_Dir::Fn("land-performance", Name)
}

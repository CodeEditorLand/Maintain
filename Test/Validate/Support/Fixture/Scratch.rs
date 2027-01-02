//! # Test::Validate::Support::Fixture::Scratch: Unique scratch directory under the shared test support root.

/// Unique scratch directory under the shared test support root.
pub(crate) fn Fn(Prefix: &str) -> std::path::PathBuf {
	TestSupport::Scratch::Dir::Fn("land-validate", Prefix)
}

//! # Test::Validate::Support::Fixture::Write_Fixture: Write one fixture file relative to a scratch root.

/// Write one fixture file relative to a scratch root.
pub(crate) fn Fn(Root: &std::path::Path, Relative: &str, Content: &str) {
	TestSupport::Scratch::Write::Fn(Root, Relative, Content);
}

//! # Test::TestImpact::Support::Temp: Unique scratch Land root with a Target directory.

/// Unique scratch Land root with a Target directory.
pub(crate) fn Fn(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	TestSupport::Scratch::Target::Fn("land-test-impact", Label)
}

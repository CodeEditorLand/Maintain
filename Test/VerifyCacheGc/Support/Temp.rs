//! # Test::VerifyCacheGc::Support::Temp: unique scratch directory with a Target directory for verification cache tests

/// Create one unique scratch directory with a Target directory for verification cache tests.
pub(crate) fn Fn(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	TestSupport::Scratch::Target::Fn("land-maintain-verify-cache-gc", Label)
}

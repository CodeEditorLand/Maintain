//! # Test::StageCache::Support::Common::Scratch_Temp: Create a temporary Land root with a Target directory for one serialized test.

/// Create a temporary Land root with a Target directory for one serialized test
/// through the shared `TestSupport::Scratch::Target` owner.
pub(crate) fn Fn(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	TestSupport::Scratch::Target::Fn("land-maintain-stage-cache", Label)
}

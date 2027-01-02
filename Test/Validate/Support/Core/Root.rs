//! # Test::Validate::Support::Core::Root: The Land workspace root above this Maintain crate.

/// The Land workspace root above this Maintain crate.
pub(crate) fn Fn() -> std::path::PathBuf {
	Runtime::Root::Fn::Fn().expect("Land root")
}

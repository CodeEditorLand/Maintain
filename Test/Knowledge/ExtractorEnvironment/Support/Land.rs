//! # Test::Knowledge::ExtractorEnvironment::Support::Land: Read one Land module relative to the Land root.

/// Read one Land module relative to the Land root.
pub(crate) fn Fn(Relative: &str) -> String {
	std::fs::read_to_string(crate::Support::LandRoot::Fn().join(Relative))
		.expect("the pinned Land source is readable")
}

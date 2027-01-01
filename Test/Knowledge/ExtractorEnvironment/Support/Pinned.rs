//! # Test::Knowledge::ExtractorEnvironment::Support::Pinned: Read one pinned Editor module relative to `src/`.

/// Read one pinned Editor module relative to `src/`.
pub(crate) fn Fn(Relative:&str) -> String {

	std::fs::read_to_string(
		crate::Support::Root::Fn()
			.join("../../Dependency/Microsoft/Dependency/Editor/src")
			.join(Relative),
	)
	.expect("the pinned Editor source is readable")
}

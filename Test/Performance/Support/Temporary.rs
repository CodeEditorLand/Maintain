//! # Test::Performance::Support::Temporary: unique scratch directory for performance tests

/// Create one unique scratch directory for a performance test.
pub(crate) fn Fn(Name: &str) -> std::path::PathBuf {
	static NEXT: std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-performance",
		&format!(
			"{Name}-{}",
			NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		),
	)
}

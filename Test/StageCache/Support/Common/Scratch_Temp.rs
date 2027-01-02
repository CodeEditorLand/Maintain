//! # Test::StageCache::Support::Common::Scratch_Temp: Create a temporary Land root with a Target directory for one serialized test.

/// Create a temporary Land root with a Target directory for one serialized test.
pub(crate) fn Fn(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-maintain-stage-cache",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

use std::sync::atomic::{AtomicUsize, Ordering};

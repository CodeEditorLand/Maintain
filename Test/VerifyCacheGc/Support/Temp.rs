//! # Test::VerifyCacheGc::Support::Temp: unique scratch directory with a Target directory for verification cache tests

/// Create one unique scratch directory with a Target directory for verification cache tests.
pub(crate) fn Fn(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-maintain-verify-cache-gc",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

use std::sync::atomic::{AtomicUsize, Ordering};

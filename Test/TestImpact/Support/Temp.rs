//! # Test::TestImpact::Support::Temp: Unique scratch Land root with a Target directory.

/// Unique scratch Land root with a Target directory.
pub(crate) fn Fn(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-test-impact",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

use std::sync::atomic::{AtomicUsize, Ordering};

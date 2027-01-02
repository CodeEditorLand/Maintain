//! # Provenance::Digest::Test::Temp: temporary provenance-store scratch root

pub(super) fn Fn(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-provenance-section",
		&format!(
			"{Label}-{}",
			NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

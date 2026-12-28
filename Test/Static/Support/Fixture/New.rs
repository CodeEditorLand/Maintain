//! # Test::Static::Support::Fixture::New: Create a fresh scratch directory for one test, removing any leftover.

impl super::Struct {

	/// Create a fresh scratch directory for one test, removing any leftover.
	pub(crate) fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("maintain-env-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}
}

//! # Test::GenerationEffect::Support::Scratch::New: Create an empty scratch root.

impl super::Struct {

	/// Create an empty scratch root.
	pub(crate) fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir().join(format!(
			"land-generation-effect-{Name}-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}
}

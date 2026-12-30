//! # Test::GenerationEffect::Support::Scratch::New: Create an empty scratch root.

impl super::Struct {
	/// Create an empty scratch root.
	pub(crate) fn New(Name:&str) -> Self {
		let Root =
			TestSupport::Scratch::Dir::Fn("land-generation-effect", Name);

		Self { Root }
	}
}

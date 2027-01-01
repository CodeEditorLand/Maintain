//! # Test::GenerationEffect::Support::Scratch::At: One file path under the scratch root.

impl super::SupportScratch {
	/// One file path under the scratch root.
	pub(crate) fn At(&self, Name: &str) -> std::path::PathBuf {
		self.Root.join(Name)
	}
}

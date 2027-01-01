//! # Test::GenerationEffect::Support::Scratch::Store: The scratch store path (not created until a write).

impl super::SupportScratch {

	/// The scratch store path (not created until a write).
	pub(crate) fn Store(&self) -> std::path::PathBuf {
		self.Root.join("Knowledge.redb")
	}
}

//! # Test::GenerationEffect::Support::Scratch::ImplDrop: A unique scratch directory for one test, removed when the value drops.

impl Drop for super::SupportScratch {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

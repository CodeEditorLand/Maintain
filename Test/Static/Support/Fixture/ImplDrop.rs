//! # Test::Static::Support::Fixture::ImplDrop: Remove the scratch directory when the fixture is dropped.

impl Drop for super::SupportFixtureRow {

	/// Remove the scratch directory when the fixture is dropped.
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

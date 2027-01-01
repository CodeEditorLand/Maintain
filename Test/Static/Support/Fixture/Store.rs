//! # Test::Static::Support::Fixture::Store: The path of the test's `Knowledge.redb` store inside the scratch directory.

impl super::SupportFixtureRow {

	/// The path of the test's `Knowledge.redb` store inside the scratch
	/// directory.
	pub(crate) fn Store(&self) -> std::path::PathBuf {
		self.Root.join("Knowledge.redb")
	}
}

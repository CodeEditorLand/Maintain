//! # Test::Static::Support::Fixture::New: Create a fresh scratch directory for one test, removing any leftover.

impl super::SupportFixtureRow {
	/// Create a fresh scratch directory for one test, removing any leftover.
	pub(crate) fn New(Name: &str) -> Self {
		let Root = TestSupport::Scratch::Dir::Fn("maintain-env", Name);

		Self { Root }
	}
}

//! # Test::Static::Support::Fixture: A scratch directory that holds one test's `Knowledge.redb` store.

/// A scratch directory that holds one test's `Knowledge.redb` store.
pub(crate) struct SupportFixtureRow {

	/// The scratch directory path.
	pub(crate) Root:PathBuf,
}

#[path = "Fixture/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "Fixture/New.rs"]
pub mod New;

#[path = "Fixture/Store.rs"]
pub mod Store;

use std::path::PathBuf;

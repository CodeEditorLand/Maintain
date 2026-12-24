//! # Test::Static::Support::Fixture: A scratch directory that holds one test's `Knowledge.redb` store.

use std::path::PathBuf;

/// A scratch directory that holds one test's `Knowledge.redb` store.
pub(crate) struct Struct {
	/// The scratch directory path.
	pub(crate) Root:PathBuf,
}

#[path = "Fixture/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "Fixture/New.rs"]
pub mod New;

#[path = "Fixture/Store.rs"]
pub mod Store;

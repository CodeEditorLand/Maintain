//! # Test::Static::Support::Fixture: A scratch directory that holds one test's `Knowledge.redb` store.

use std::path::PathBuf;

/// A scratch directory that holds one test's `Knowledge.redb` store.
pub(crate) struct Struct {
	/// The scratch directory path.
	pub(crate) Root:PathBuf,
}

pub mod ImplDrop;

pub mod New;

pub mod Store;

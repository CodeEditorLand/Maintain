//! # Test::GenerationEffect::Support::Scratch: A unique scratch directory for one test, removed when the value drops.

use std::path::PathBuf;

/// A unique scratch directory for one test, removed when the value drops.
pub(crate) struct Struct {
	/// The scratch root.
	Root:PathBuf,
}

pub mod At;

pub mod ImplDrop;

pub mod New;

pub mod Store;

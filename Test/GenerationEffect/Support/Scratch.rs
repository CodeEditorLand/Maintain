//! # Test::GenerationEffect::Support::Scratch: A unique scratch directory for one test, removed when the value drops.

/// A unique scratch directory for one test, removed when the value drops.
pub(crate) struct SupportScratch {

	/// The scratch root.
	Root:PathBuf,
}

#[path = "Scratch/At.rs"]
pub mod At;

#[path = "Scratch/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "Scratch/New.rs"]
pub mod New;

#[path = "Scratch/Store.rs"]
pub mod Store;

use std::path::PathBuf;

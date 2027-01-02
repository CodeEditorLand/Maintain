//! # Build::Package::Tests::Support::Scratch::Temp: one scratch directory removed on drop

pub mod Drop;

pub mod New;

pub mod Write;

/// One scratch directory removed on drop.
pub(crate) struct Struct {
	/// Scratch directory root.
	pub(crate) Path: PathBuf,
}

use std::path::PathBuf;

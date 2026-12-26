//! # LibraryMaintain::Fixture::Environment::Scratch::With_Scratch: run one poison over a scratch copy
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <Name>, <Work>) -> Result<T, String>`: runs `Work` over a
//!   fresh scratch copy of the store and removes the scratch directory before
//!   returning.
//!
//! ## Limits
//!
//! - Cleans up even when `Work` fails; the error from removing the directory is
//!   discarded.

/// Run one poison over a fresh scratch copy of the store and clean it up.
pub fn Fn<T>(
	StorePath:&Path,

	Name:&str,

	Work:impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {

	let At = Scratch_Store::Fn(StorePath, Name)?;

	let Outcome = Work(&At);

	if let Some(Dir) = At.parent() {
		let _ = std::fs::remove_dir_all(Dir);
	}

	Outcome
}

use std::path::Path;

use super::Scratch_Store;

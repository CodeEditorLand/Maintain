//! # Console::Dispatch::Model::Compositions: Composition rows
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `compositions`
//!   Console command: Composition rows.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Composition rows.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for Each in Store::Contract::Composition::Read(&Path)? {
		println!("{:<16} {}", Each.ID, Each.Capabilities.join(", "));
	}

	Ok(())
}

use std::path::Path;

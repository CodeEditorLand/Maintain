//! # Console::Dispatch::Compositions: Composition rows
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `compositions`
//!   Console command: Composition rows.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Composition rows.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	for Each in Store::Composition::Read(&Path)? {
		println!("{:<16} {}", Each.ID, Each.Capabilities.join(", "));
	}

	Ok(())
}

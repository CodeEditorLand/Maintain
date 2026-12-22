//! # Console::Dispatch::Commands: derived VSCode commands (optional substring)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `commands`
//!   Console command: derived VSCode commands (optional substring).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Derived VSCode commands (optional substring).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	super::super::List_Commands(&Path, Words.get(1).copied())?;

	Ok(())
}

//! # Console::Dispatch::Model::Walk: meaning walk over Schema (type -> members/extends -> types)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `walk` Console
//!   command: meaning walk over Schema (type -> members/extends -> types).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Meaning walk over Schema (type -> members/extends -> types).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: walk <Name>");

		return Ok(());
	}

	crate::Code::Entry::Eval::Fn(
		&Path,

		&format!("walk {}", Words[1..].join(" ")),

		Watched,
	)?;

	Ok(())
}

use std::path::Path;

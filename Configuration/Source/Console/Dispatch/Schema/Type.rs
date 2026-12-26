//! # Console::Dispatch::Schema::Type: one VSCode declaration (members, extends, holes)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `type` Console
//!   command: one VSCode declaration (members, extends, holes).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One VSCode declaration (members, extends, holes).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: type <Name>");

		return Ok(());
	}

	crate::Code::Entry::Eval::Fn(
		&Path,

		&format!("type {}", Words[1..].join(" ")),

		Watched,
	)?;

	Ok(())
}

use std::path::Path;

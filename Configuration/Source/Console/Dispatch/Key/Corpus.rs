//! # Console::Dispatch::Key::Corpus: one session's turns as JSONL (redacted corpus export): corpus <session>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `corpus`
//!   Console command: one session's turns as JSONL (redacted corpus export):
//!   corpus <session>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One session's turns as JSONL (redacted corpus export): corpus <session>.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: corpus <session>");

		return Ok(());
	}

	match Store::Knowledge::Turn::Export::Fn(&Path, Words[1]) {
		Ok(Text) => print!("{Text}"),

		Err(Why) => println!("{Why}"),
	}

	Ok(())
}

use std::path::Path;

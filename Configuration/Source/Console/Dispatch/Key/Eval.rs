//! # Console::Dispatch::Key::Eval: the value behind a key: Element[/family] or Family/ID
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `eval` Console
//!   command: the value behind a key: Element[/family] or Family/ID.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// The value behind a key: Element[/family] or Family/ID.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: eval <key>  (Element name, or Family/ID)");

		return Ok(());
	}

	println!("{}", Store::Foundation::Eval::Fn(&Path, &Words[1..].join("/"))?);

	Ok(())
}

use std::path::Path;

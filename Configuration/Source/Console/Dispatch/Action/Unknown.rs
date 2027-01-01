//! # Console::Dispatch::Action::Unknown: print the unknown-command hint for the reserved forms
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: prints the
//!   unknown-command hint naming `Words[0]` for the reserved forms that have no
//!   command yet.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Print the unknown-command hint for the reserved forms.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	println!("unknown command `{}`; type `help`", Words[0]);

	Ok(())
}

use std::path::Path;

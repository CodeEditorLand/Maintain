//! # Console::Dispatch::Row::Session: one session: session <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `session`
//!   Console command: one session: session <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One session: session <id>.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: session <id>");

		return Ok(());
	}

	let Rows = M!(Store::Knowledge::Session::Read(&Path) |> Default);

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("session `{}` is absent", Words[1]);

			return Ok(());
		}));

	println!(
		"{} started={} ended={} revision={} selection={}",
		One.ID, One.Started, One.Ended, One.Revision, One.Selection
	);

	Ok(())
}

use std::path::Path;

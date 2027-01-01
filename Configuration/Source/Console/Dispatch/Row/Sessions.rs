//! # Console::Dispatch::Row::Sessions: Session rows: id, started, ended, revision, selection
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `sessions`
//!   Console command: Session rows: id, started, ended, revision, selection.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Session rows: id, started, ended, revision, selection.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = M!(Store::Knowledge::Session::Read(&Path) |> Default);

	println!("{} session(s)", Rows.len());

	for Each in Rows {
		println!(
			"{} started={} ended={} revision={} selection={}",
			Each.ID, Each.Started, Each.Ended, Each.Revision, Each.Selection
		);
	}

	Ok(())
}

use std::path::Path;

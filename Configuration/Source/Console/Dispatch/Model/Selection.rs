//! # Console::Dispatch::Model::Selection: Selection rows (active composition, destination)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `selection`
//!   Console command: Selection rows (active composition, destination).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Selection rows (active composition, destination).
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = M!(Store::Contract::Selection::Read(&Path) |> Default);

	for Each in Rows {
		println!(
			"{} composition={} host={}",
			Each.ID, Each.Composition, Each.Host
		);
	}

	Ok(())
}

use std::path::Path;

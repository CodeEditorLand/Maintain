//! # Console::Dispatch::Reduce::Reducers: Reducer rows (id, element, kind, reads, writes)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `reducers`
//!   Console command: Reducer rows (id, element, kind, reads, writes).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Reducer rows (id, element, kind, reads, writes).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = M!(Store::Flow::Reducer::Read(&Path) |> Default);

	for Each in Rows {
		println!(
			"{:<30} {:<10} {:<8} reads {:<64} writes {}",

			Each.ID,

			Each.Element,

			Each.Kind,

			Each.Reads.join(","),

			Each.Writes.join(",")
		);
	}

	Ok(())
}

use std::path::Path;

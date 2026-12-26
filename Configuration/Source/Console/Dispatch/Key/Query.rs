//! # Console::Dispatch::Key::Query: query graph views: digests, memo
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `query`
//!   Console command: query graph views: digests, memo.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Query graph views: digests, memo.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	match Words.get(1).copied() {
		Some("digests") => {
			for One in Store::Foundation::Family::All::Fn() {
				let Rows = (One.Count)(&Path).unwrap_or(0);

				if Rows == 0 {
					continue;
				}

				let Digest = Store::Foundation::Family::Table_Digest::Fn(
					&Path, One.Name,
				)?;

				println!("{} rows={Rows} digest={Digest}", One.Name);
			}
		},

		_ => println!("usage: query digests"),
	}

	Ok(())
}

use std::path::Path;

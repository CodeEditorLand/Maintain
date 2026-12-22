//! # Console::Dispatch::Families: every family descriptor: name, title, rows, keys mode
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `families`
//!   Console command: every family descriptor: name, title, rows, keys mode.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Every family descriptor: name, title, rows, keys mode.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	for One in Store::Family::All() {
		let Mode = match One.Key_Mode {
			Tabular::Descriptor::Key_Mode::Full => "Full",

			Tabular::Descriptor::Key_Mode::Summary => "Summary",

			Tabular::Descriptor::Key_Mode::None => "None",
		};

		println!(
			"{} title={} rows={} keys={Mode}",

			One.Name,

			One.Title,

			(One.Count)(&Path).unwrap_or(0)
		);
	}

	Ok(())
}

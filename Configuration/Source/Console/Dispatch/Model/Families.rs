//! # Console::Dispatch::Model::Families: every family descriptor: name, title, rows, keys mode
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `families`
//!   Console command: every family descriptor: name, title, rows, keys mode.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Every family descriptor: name, title, rows, keys mode.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {
	let Snapshot = match Path.is_file() {
		true => Some(Store::Foundation::Family::Snapshot::Fn(Path)?),

		false => None,
	};

	for One in Store::Foundation::Family::All::Fn() {
		let Mode = match One.Key_Mode {
			Tabular::Record::Descriptor::Key_Mode::Enum::Full => "Full",

			Tabular::Record::Descriptor::Key_Mode::Enum::Summary => "Summary",

			Tabular::Record::Descriptor::Key_Mode::Enum::None => "None",
		};

		println!(
			"{} title={} rows={} keys={Mode}",
			One.Name,
			One.Title,
			match &Snapshot {
				Some(Snapshot) => Snapshot.Count(One.Name)?,

				None => 0,
			}
		);
	}

	Ok(())
}

use std::path::Path;

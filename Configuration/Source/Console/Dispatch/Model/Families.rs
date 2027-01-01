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
		let Mode = One.Key_Mode().As_Str();

		let Name = One.Name();

		println!(
			"{} title={} rows={} keys={Mode}",

			Name,

			One.Title(),

			match &Snapshot {
				Some(Snapshot) => Snapshot.Count(&Name)?,

				None => 0,
			}
		);
	}

	Ok(())
}

use std::path::Path;

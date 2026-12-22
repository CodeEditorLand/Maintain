//! # Console::Dispatch::Family: one family descriptor: family <Name>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `family`
//!   Console command: one family descriptor: family <Name>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// One family descriptor: family <Name>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Name = M!(Let_Some(Words.get(1), Name, {
		println!("usage: family <Name>");

		return Ok(());
	}));

	match Store::Family::All().iter().find(|Each| Each.Name == &Name[..]) {
		Some(One) => {
			let Mode = match One.Key_Mode {
				Tabular::Descriptor::Key_Mode::Full => "Full",

				Tabular::Descriptor::Key_Mode::Summary => "Summary",

				Tabular::Descriptor::Key_Mode::None => "None",
			};

			println!(
				"family {} schema={} title={} check={} keys={Mode} \
				 rows={}",
				One.Name,

				One.Schema,

				One.Title,

				One.Check,

				(One.Count)(&Path).unwrap_or(0)
			);

			println!("  subject: {}", One.Subject);

			println!("  field: {}", One.Field.join(", "));

			println!("  reads: {}", One.Reads.join(", "));

			println!("  message: {}", One.Message);
		},

		None => println!("family: '{Name}' is unknown"),
	}

	Ok(())
}

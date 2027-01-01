//! # Console::Dispatch::Row::Reference: one Reference row: reference <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `reference`
//!   Console command: one Reference row: reference <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One Reference row: reference <id>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let ID = M!(Let_Some(Words.get(1), ID, {
		println!("usage: reference <id>");

		return Ok(());
	}));

	match Store::Foundation::Reference::Read(&Path)?
		.into_iter()
		.find(|Each| Each.ID == *ID)

	{
		Some(Each) => {
			println!(
				"{} source={} concepts={} family={}",

				Each.ID,

				Each.Source,

				Each.Concepts.join(", "),

				Each.Family
			)
		},

		None => println!("reference: '{ID}' is absent"),
	}

	Ok(())
}

use std::path::Path;

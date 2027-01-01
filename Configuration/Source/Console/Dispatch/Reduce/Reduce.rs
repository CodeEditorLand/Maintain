//! # Console::Dispatch::Reduce::Reduce: run a registered reducer (Reducer::Run)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `reduce`
//!   Console command: run a registered reducer (Reducer::Run).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Run a registered reducer (Reducer::Run).
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: reduce <reducer> (reducers)");

		return Ok(());
	}

	match Store::Flow::Reducer::Run::Fn(&Path, Words[1]) {
		Ok(Message) => println!("{Message}"),

		Err(Why) => {
			let Element =
				Store::Flow::Reducer::Read(&Path).ok().and_then(|Rows| {
					Rows.into_iter()
						.find(|Each| Each.ID == Words[1])
						.map(|Each| Each.Element)
				});

			match Element.as_deref() {
				Some("Rest") => {
					match crate::Console::Support::Rest_Reducer::Fn(Words[1]) {
						Ok(Message) => println!("{Message}"),

						Err(External) => {
							println!("refused: {Why} (external: {External})");
						},
					}
				},

				_ => {
					println!("refused: {Why}");
				},
			}
		},
	}

	Ok(())
}

use std::path::Path;

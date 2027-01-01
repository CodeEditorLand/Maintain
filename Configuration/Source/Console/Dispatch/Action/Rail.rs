//! # Console::Dispatch::Action::Rail: write one rail state: rail <id> <On|Off>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `rail` Console
//!   command: write one rail state: rail <id> <On|Off>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Write one rail state: rail <id> <On|Off>.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 3 {
		println!("usage: rail <id> <On|Off>");

		return Ok(());
	}

	let Existing = Store::Flow::Rail::Read(&Path)?;

	let mut Row = match Existing.iter().find(|Each| Each.ID == Words[1]) {
		Some(Found) => Found.clone(),

		None => {
			Store::Flow::Rail::Type {
				Digest: String::new(),

				ID: Words[1].to_string(),

				Seq: 0,

				State: String::new(),
			}
		},
	};

	Row.State = Words[2].to_string();

	Row.Seq += 1;

	println!(
		"rail {} -> {} ({} row(s) written)",
		Words[1],
		Words[2],
		Store::Flow::Rail::Write(&Path, &[Row])?
	);

	Ok(())
}

use std::path::Path;

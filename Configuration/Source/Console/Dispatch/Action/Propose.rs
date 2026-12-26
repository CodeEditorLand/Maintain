//! # Console::Dispatch::Action::Propose: append a Proposed candidate: propose <id> <subject> <kind> <gate>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `propose`
//!   Console command: append a Proposed candidate: propose <id> <subject>
//!   <kind> <gate>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Append a Proposed candidate: propose <id> <subject> <kind> <gate>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 5 {
		println!("usage: propose <id> <subject> <kind> <gate>");

		return Ok(());
	}

	let Evidence = vec![String::from("review")];

	match Store::Knowledge::Candidate::Propose::Fn(
		&Path,

		Words[1],

		Words[2],

		Words[3],

		"proposed during review",

		&Evidence,

		Words[4],
	) {
		Ok(One) => {
			let Keys = Store::Flow::Reducer::Run::Fn(&Path, "Key::Collect")
				.unwrap_or_else(|Why| Why);

			println!("candidate {} status={} {Keys}", One.ID, One.Status);
		},

		Err(Why) => println!("{Why}"),
	}

	Ok(())
}

use std::path::Path;

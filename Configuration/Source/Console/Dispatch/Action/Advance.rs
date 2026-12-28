//! # Console::Dispatch::Action::Advance: pure machine advance
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `advance`
//!   Console command: pure machine advance.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Pure machine advance.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 4 {
		println!("usage: advance <StateFamily> <state> <event>");

		return Ok(());
	}

	let Rows =
		Store::Lifecycle::Transition::Derive::Candidates::Fn(&Path, Words[1])?;

	match Rows
		.into_iter()
		.find(|Each| Each.From == Words[2] && Each.Event == Words[3])

	{
		Some(One) => {
			println!(
				"{} {} --{}--> {} guard={}",

				Words[1], One.From, One.Event, One.To, One.Guard
			)
		},

		None => {
			println!(
				"advance: {} has no transition `{}` from `{}`",

				Words[1], Words[3], Words[2]
			)
		},
	}

	Ok(())
}

use std::path::Path;

//! # Console::Dispatch::Action::Machines: Machine transitions
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `machines`
//!   Console command: Machine transitions.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Machine transitions.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Name = M!(Let_Some(Words.get(1), Name, {
		println!("usage: machines <StateFamily>");

		return Ok(());
	}));

	match Store::Lifecycle::Transition::Derive::Candidates::Fn(&Path, Name) {
		Ok(Rows) if Rows.is_empty() => {
			println!("machines: {Name} has no events in its module");
		},

		Ok(Rows) => {
			for Each in Rows {
				println!(
					"{Name} {} --{}--> {} guard={}",
					Each.From, Each.Event, Each.To, Each.Guard
				);
			}
		},

		Err(Why) => println!("machines: {Why}"),
	}

	Ok(())
}

use std::path::Path;

//! # Console::Dispatch::Surface::Terminal: one terminal state: terminal <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `terminal`
//!   Console command: one terminal state: terminal <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One terminal state: terminal <id>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: terminal <id>");

		return Ok(());
	}

	let Rows = M!(Store::Lifecycle::Terminal::Read(&Path) |> Default);

	match Rows.iter().find(|Each| Each.ID == Words[1]) {
		Some(One) => {
			println!(
				"{} owner={} kind={} trigger={} code={} cleanup={} \
				 gate={}",
				One.ID,

				One.Owner,

				One.Kind,

				One.Trigger,

				One.Code,

				One.Cleanup.join(" -> "),

				One.Gate
			)
		},

		None => println!("exit `{}` is absent", Words[1]),
	}

	Ok(())
}

use std::path::Path;

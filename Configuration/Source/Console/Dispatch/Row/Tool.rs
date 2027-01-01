//! # Console::Dispatch::Row::Tool: one tool: tool <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `tool` Console
//!   command: one tool: tool <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One tool: tool <id>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: tool <id>");

		return Ok(());
	}

	let Rows = M!(Store::Knowledge::Tool::Read(&Path) |> Default);

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("tool `{}` is absent", Words[1]);

			return Ok(());
		}));

	println!(
		"{} digest={} reads={} writes={} gate={}",

		One.ID,

		One.Digest,

		One.Reads.join(","),

		One.Writes.join(","),

		One.Gate
	);

	Ok(())
}

use std::path::Path;

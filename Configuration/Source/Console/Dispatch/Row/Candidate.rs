//! # Console::Dispatch::Row::Candidate: one candidate: candidate <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `candidate`
//!   Console command: one candidate: candidate <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One candidate: candidate <id>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: candidate <id>");

		return Ok(());
	}

	let Rows = M!(Store::Knowledge::Candidate::Read(&Path) |> Default);

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("candidate `{}` is absent", Words[1]);

			return Ok(());
		}));

	println!(
		"{} status={} kind={} subject={} score={} why={} evidence={} \
		 gate={} tool={} input={} output={}",
		One.ID,

		One.Status,

		One.Kind,

		One.Subject,

		One.Score,

		One.Why,

		One.Evidence.join(","),

		One.Gate,

		One.Tool,

		One.Input,

		One.Output
	);

	Ok(())
}

use std::path::Path;

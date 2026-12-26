//! # Console::Dispatch::Graph::Port: one port with its derived machine transitions: port <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `port` Console
//!   command: one port with its derived machine transitions: port <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One port with its derived machine transitions: port <id>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: port <id>");

		return Ok(());
	}

	let Rows = M!(Store::Workflow::Port::Read(&Path) |> Default);

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("port `{}` is absent", Words[1]);

			return Ok(());
		}));

	println!(
		"{} hooks={} machine={} contract={}",

		One.ID,

		One.Hooks.join(","),

		One.Lifecycle,

		One.Contract
	);

	for Each in Store::Workflow::Port::Lifecycle::Fn(One) {
		println!(
			"  {} --{}--> {} [{}]",

			Each.From, Each.Event, Each.To, Each.Guard
		);
	}

	Ok(())
}

use std::path::Path;

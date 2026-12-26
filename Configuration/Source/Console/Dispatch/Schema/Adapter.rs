//! # Console::Dispatch::Schema::Adapter: one adapter: adapter <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `adapter`
//!   Console command: one adapter: adapter <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One adapter: adapter <id>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: adapter <id>");

		return Ok(());
	}

	let Rows = M!(Store::Knowledge::Adapter::Read(&Path) |> Default);

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("adapter `{}` is absent", Words[1]);

			return Ok(());
		}));

	println!(
		"{} element={} root={} phases={} derive={} gate={} metric={} \
		 apply={}",
		One.ID,

		One.Element,

		One.Root,

		One.Phases.join(","),

		One.Derive,

		One.Gate,

		One.Metric,

		One.Apply
	);

	Ok(())
}

use std::path::Path;

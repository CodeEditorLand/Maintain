//! # Console::Dispatch::Journal::Statefamilies: StateFamily rows: name, module:line, members (optional filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the
//!   `statefamilies` Console command: StateFamily rows: name, module:line,
//!   members (optional filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// StateFamily rows: name, module:line, members (optional filter).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = M!(Words.get(1).map(|Each| Each.to_lowercase()) |> Default);

	let mut Count = 0usize;

	for Each in Store::Lifecycle::StateFamily::Read(&Path)? {
		if Filter.is_empty()

			|| format!("{} {}", Each.Name, Each.Module)
				.to_lowercase()
				.contains(&Filter)

		{
			Count += 1;

			println!(
				"{} {}:{} [{}]",

				Each.Name,

				Each.Module,

				Each.Line,

				Each.Members.join(",")
			);
		}
	}

	println!("{Count} state family(ies)");

	Ok(())
}

use std::path::Path;

//! # Console::Dispatch::Surface::Exits: terminal states: every exit boundary with owner, kind, trigger, code
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `exits`
//!   Console command: terminal states: every exit boundary with owner, kind,
//!   trigger, code.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Terminal states: every exit boundary with owner, kind, trigger, code.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

	let Rows = M!(Store::Lifecycle::Terminal::Read(&Path) |> Default);

	println!("{} terminal(s)", Rows.len());

	for Each in &Rows {
		if !Filter.is_empty()

			&& !Each.ID.to_lowercase().contains(&Filter)

			&& !Each.Owner.to_lowercase().contains(&Filter)

			&& !Each.Kind.to_lowercase().contains(&Filter)

		{
			continue;
		}

		println!(
			"  {:<24} {:<9} {:<9} {}  code={}",

			Each.ID, Each.Owner, Each.Kind, Each.Trigger, Each.Code
		);
	}

	Ok(())
}

use std::path::Path;

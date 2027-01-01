//! # Console::Dispatch::Journal::Receipts: Receipt rows, optional filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `receipts`
//!   Console command: Receipt rows, optional filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Receipt rows, optional filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

	let Rows:Vec<_> = Store::Workflow::Receipt::Read(&Path)?
		.into_iter()
		.filter(|Each| {
			Filter.is_empty()

				|| Each.Element.to_lowercase().contains(&Filter)

				|| Each.Rule.to_lowercase().contains(&Filter)

				|| Each.Verdict.to_lowercase().contains(&Filter)
		})
		.collect();

	println!("{} receipt(s)", Rows.len());

	for Each in Rows.iter().rev().take(16) {
		let Short:String = Each.Output.chars().take(12).collect();

		println!(
			"{:<10} {:<32} {:<22} {:<12} {:<10} {}",

			Each.Element, Each.ID, Each.Rule, Short, Each.Verdict, Each.Gate
		);
	}

	Ok(())
}

use std::path::Path;

//! # Console::Dispatch::Graph::Trees: derived source trees: id, element, counts, prefixes (optional filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `trees`
//!   Console command: derived source trees: id, element, counts, prefixes
//!   (optional filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Derived source trees: id, element, counts, prefixes (optional filter).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	let Rows = M!(Store::Knowledge::Tree::Read(&Path) |> Default);

	println!("{} tree(s)", Rows.len());

	for Each in Rows.iter().filter(|Each| {
		match &Filter {
			Some(Needle) => Each.ID.contains(&Needle[..]),

			None => true,
		}
	}) {
		println!(
			"{:<24} element={:<8} services={} schemas={} commands={} \
			 prefixes={}",
			Each.ID,

			Each.Element,

			Each.Services,

			Each.Schemas,

			Each.Commands,

			Each.Prefixes.join(",")
		);
	}

	Ok(())
}

use std::path::Path;

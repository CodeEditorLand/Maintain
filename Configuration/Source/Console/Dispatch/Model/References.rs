//! # Console::Dispatch::Model::References: Reference rows: id, source, concepts, family (optional family filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `references`
//!   Console command: Reference rows: id, source, concepts, family (optional
//!   family filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Reference rows: id, source, concepts, family (optional family filter).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	for Each in Store::Foundation::Reference::Read(&Path)? {
		match &Filter {
			Some(Filter) => {
				if &Each.Family != Filter {
					continue;
				}
			},

			None => {},
		}

		println!(
			"{} {} [{}] family={}",

			Each.ID,

			Each.Source,

			Each.Concepts.join(","),

			Each.Family
		);
	}

	Ok(())
}

use std::path::Path;

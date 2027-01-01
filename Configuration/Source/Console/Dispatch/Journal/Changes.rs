//! # Console::Dispatch::Journal::Changes: Change journal (optional path prefix)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `changes`
//!   Console command: Change journal (optional path prefix).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Change journal (optional path prefix).
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Filter = M!(Words.get(1).copied() |> Default);

	let Rows: Vec<Store::Knowledge::Change::Type> =
		Store::Knowledge::Change::Read(&Path)?
			.into_iter()
			.filter(|Each| Filter.is_empty() || Each.Path.starts_with(Filter))
			.collect();

	println!("{} change(s)", Rows.len());

	for Each in Rows.iter().take(12) {
		println!("  {:<48} {} {}", Each.Path, Each.Predicate, Each.Verdict);
	}

	Ok(())
}

use std::path::Path;

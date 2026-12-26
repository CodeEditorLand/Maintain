//! # Console::Dispatch::Journal::Requirement: Requirement rows, optional filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `requirement`
//!   Console command: Requirement rows, optional filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Requirement rows, optional filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

	let Rows:Vec<_> = Store::Projection::Requirement::Read(&Path)?
		.into_iter()
		.filter(|Each| {
			Filter.is_empty()

				|| Each.Element.to_lowercase().contains(&Filter)

				|| Each.ID.to_lowercase().contains(&Filter)

				|| Each.Status.to_lowercase().contains(&Filter)
		})
		.collect();

	println!("{} requirement(s)", Rows.len());

	for Each in &Rows {
		println!(
			"{:<32} {:<8} {:<24} {:<48} {}",

			Each.ID, Each.Status, Each.Predicate, Each.Subject, Each.Gate
		);
	}

	Ok(())
}

use std::path::Path;

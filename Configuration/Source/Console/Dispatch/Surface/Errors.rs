//! # Console::Dispatch::Surface::Errors: tailored error contracts per boundary (id, kind, code, when, recovery), optional exact id
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `errors`
//!   Console command: tailored error contracts per boundary (id, kind, code,
//!   when, recovery), optional exact id.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Tailored error contracts per boundary (id, kind, code, when, recovery),
/// optional exact id.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	let Rows:Vec<_> = M!(Store::Foundation::Error::Read(&Path) |> Default)
		.into_iter()
		.filter(|Each| {
			match Filter {
				Some(ID) => Each.ID == ID,

				None => true,
			}
		})
		.collect();

	println!("{} error contract(s)", Rows.len());

	for Each in &Rows {
		println!(
			"  {:<28} {:<14} {:<8} {}  when={} recovery={}",

			Each.ID,

			Each.Boundary,

			Each.Kind,

			Each.Code,

			Each.When,

			Each.Recovery
		);
	}

	Ok(())
}

use std::path::Path;

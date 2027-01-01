//! # Console::Dispatch::Schema::Adapters: Adapter rows: id, element, root, gate
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `adapters`
//!   Console command: Adapter rows: id, element, root, gate.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Adapter rows: id, element, root, gate.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = M!(Store::Knowledge::Adapter::Read(&Path) |> Default);

	println!("{} adapter(s)", Rows.len());

	for Each in Rows {
		println!(
			"{:<24} element={:<8} root={} gate={}",
			Each.ID, Each.Element, Each.Root, Each.Gate
		);
	}

	Ok(())
}

use std::path::Path;

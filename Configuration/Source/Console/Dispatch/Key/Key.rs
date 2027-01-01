//! # Console::Dispatch::Key::Key: keys whose id contains the needle (any family)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `key` Console
//!   command: keys whose id contains the needle (any family).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Keys whose id contains the needle (any family).
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: key <needle>");

		return Ok(());
	}

	let Needle = Words[1].to_lowercase();

	let Rows = M!(Store::Inventory::Key::Read(&Path) |> Default);

	let Hits: Vec<_> = Rows
		.iter()
		.filter(|Each| Each.ID.to_lowercase().contains(&Needle))
		.collect();

	println!("{} key(s) matching `{}`", Hits.len(), Words[1]);

	for Each in Hits.iter().take(40) {
		println!("  {:<14} {:<44} {}", Each.Family, Each.ID, Each.Source);
	}

	Ok(())
}

use std::path::Path;

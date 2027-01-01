//! # Console::Dispatch::Key::Keys: Keys rows (derived key space: families + counts)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `keys` Console
//!   command: Keys rows (derived key space: families + counts).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Keys rows (derived key space: families + counts).
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = M!(Store::Inventory::Key::Read(&Path) |> Default);

	let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

	if Filter.is_empty() {
		let mut Families: BBTreeMap<String, usize> = BBTreeMap::new();

		for Each in &Rows {
			*Families.entry(Each.Family.clone()).or_insert(0) += 1;
		}

		println!("{} key(s) in {} families", Rows.len(), Families.len());

		for (Family, Count) in Families {
			println!("  {:<14} {}", Family, Count);
		}
	} else {
		let Hits: Vec<_> = Rows
			.iter()
			.filter(|Each| Each.Family.to_lowercase().contains(&Filter))
			.collect();

		println!("{} key(s) in family `{}`", Hits.len(), Words[1]);

		for Each in Hits.iter().take(40) {
			println!("  {:<14} {:<44} {}", Each.Family, Each.ID, Each.Source);
		}
	}

	Ok(())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

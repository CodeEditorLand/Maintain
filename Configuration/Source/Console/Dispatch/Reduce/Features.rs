//! # Console::Dispatch::Reduce::Features: Feature rows, optional filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `features`
//!   Console command: Feature rows, optional filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Feature rows, optional filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

	let Rows = M!(Store::Contract::Feature::Read(&Path) |> Default);

	for Each in Rows {
		if !Filter.is_empty()

			&& !Each.ID.to_lowercase().contains(&Filter)

			&& !Each.Element.to_lowercase().contains(&Filter)

		{
			continue;
		}

		println!(
			"{:<16} {:<10} capability={} reducer={} macro={} \
			 checks={} type={} rails={}",
			Each.ID,

			Each.Element,

			Each.Capability,

			Each.Reducer,

			Each.Macro,

			Each.Checks.join(","),

			if Each.Type.is_empty() { "hole" } else { &Each.Type },

			Each.Rails.join(",")
		);
	}

	Ok(())
}

use std::path::Path;

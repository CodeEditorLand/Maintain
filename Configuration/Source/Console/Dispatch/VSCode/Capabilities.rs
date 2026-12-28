//! # Console::Dispatch::VSCode::Capabilities: Capability rows (compiled/feature/tokens), optional filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `capabilities`
//!   Console command: Capability rows (compiled/feature/tokens), optional
//!   filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Capability rows (compiled/feature/tokens), optional filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

	for Each in Store::Contract::Capability::Read(&Path)? {
		if !Filter.is_empty()

			&& !Each.ID.to_lowercase().contains(&Filter)

			&& !Each.Feature.to_lowercase().contains(&Filter)

		{
			continue;
		}

		println!(
			"{:<16} compiled={} feature={} tokens={}",

			Each.ID,

			Each.Compiled,

			Each.Feature,

			Each.Tokens.len()
		);
	}

	Ok(())
}

use std::path::Path;

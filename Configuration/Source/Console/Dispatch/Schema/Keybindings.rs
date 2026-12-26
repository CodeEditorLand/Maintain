//! # Console::Dispatch::Schema::Keybindings: keybindings (command, key, when, platform, module:line), optional command filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `keybindings`
//!   Console command: keybindings (command, key, when, platform, module:line),
//!   optional command filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Keybindings (command, key, when, platform, module:line), optional command
/// filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	for Each in Store::Inventory::Keybinding::Read(&Path)? {
		match &Filter {
			Some(Filter) => {
				if !Each.Command.contains(&Filter[..]) {
					continue;
				}
			},

			None => {},
		}

		println!(
			"{} key={} when={} platform={} module={}:{}",

			Each.Command,

			Each.Key,

			Each.When,

			Each.Platform,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;

//! # Console::Dispatch::Schema::Menus: menu items (command, group, when, module:line), optional command filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `menus`
//!   Console command: menu items (command, group, when, module:line), optional
//!   command filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Menu items (command, group, when, module:line), optional command filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	for Each in Store::Inventory::Menu::Read(&Path)? {
		match &Filter {
			Some(Filter) => {
				if !Each.Command.contains(&Filter[..]) {
					continue;
				}
			},

			None => {},
		}

		println!(
			"{} group={} when={} module={}:{}",

			Each.Command,

			Each.Group,

			Each.When,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;

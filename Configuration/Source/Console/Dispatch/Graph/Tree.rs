//! # Console::Dispatch::Graph::Tree: one source tree: tree <id>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `tree` Console
//!   command: one source tree: tree <id>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One source tree: tree <id>.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: tree <id>");

		return Ok(());
	}

	let Rows = M!(Store::Knowledge::Tree::Read(&Path) |> Default);

	let One =
		M!(Let_Some(Rows.iter().find(|Each| Each.ID == Words[1]), One, {
			println!("tree `{}` is absent", Words[1]);

			return Ok(());
		}));

	println!(
		"{} element={} prefixes={} services={} channels={} proxies={} \
		 schemas={} commands={} conditions={} events={} \
		 statefamilies={} keybindings={} extensionpoints={} menus={}",
		One.ID,

		One.Element,

		One.Prefixes.join(","),

		One.Services,

		One.Channels,

		One.Proxies,

		One.Schemas,

		One.Commands,

		One.Conditions,

		One.Events,

		One.StateFamilies,

		One.Keybindings,

		One.ExtensionPoints,

		One.Menus
	);

	Ok(())
}

use std::path::Path;

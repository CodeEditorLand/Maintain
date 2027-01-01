//! # Console::Dispatch::Journal::Events: Event rows: service, name, module:line (optional service filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `events`
//!   Console command: Event rows: service, name, module:line (optional service
//!   filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Event rows: service, name, module:line (optional service filter).
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Filter = M!(Words.get(1).map(|Each| Each.to_lowercase()) |> Default);

	let mut Count = 0usize;

	for Each in Store::Lifecycle::Event::Read(&Path)? {
		if Filter.is_empty() || Each.Service.to_lowercase().contains(&Filter) {
			Count += 1;

			println!(
				"{} {}:{} {}",
				Each.Service, Each.Name, Each.Module, Each.Line
			);
		}
	}

	println!("{Count} event(s)");

	Ok(())
}

use std::path::Path;

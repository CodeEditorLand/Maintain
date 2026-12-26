//! # Console::Dispatch::Surface::Env: Env rows: key, profiles, value (optional key filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `env` Console
//!   command: Env rows: key, profiles, value (optional key filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Env rows: key, profiles, value (optional key filter).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = M!(Words.get(1).map(|Each| Each.to_lowercase()) |> Default);

	let mut Count = 0usize;

	for Each in Store::Runtime::Env::Read(&Path)? {
		if Filter.is_empty() || Each.Key.to_lowercase().contains(&Filter) {
			Count += 1;

			println!(
				"{} [{}] = {} {} {}",

				Each.Key,

				Each.Profiles.join(","),

				Each.Value,

				Each.Verdict,

				Each.Reader
			);
		}
	}

	println!("{Count} env key(s)");

	Ok(())
}

use std::path::Path;

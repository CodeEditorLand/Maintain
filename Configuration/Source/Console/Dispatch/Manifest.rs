//! # Console::Dispatch::Manifest: expected manifest from rails (included/forbidden)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `manifest`
//!   Console command: expected manifest from rails (included/forbidden).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Expected manifest from rails (included/forbidden).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: manifest <composition>");

		return Ok(());
	}

	let Capabilities = Store::Capability::Read(&Path)?;

	let Compositions = Store::Composition::Read(&Path)?;

	let Routes = Store::Route::Read(&Path)?;

	let Composition = M!(Let_Some(
		Compositions.iter().find(|Each| Each.ID == Words[1]),

		Composition,

		{
			println!("composition `{}` is absent", Words[1]);

			return Ok(());
		}
	));

	let (Rails, _) = Store::Rail::Reduce(
		&Capabilities,

		&Compositions,

		&Routes,

		&Composition.ID,

		&[],
	)?;

	let Manifest = Store::Manifest::Derive_From_Rails(
		Composition,

		&Rails,

		&Capabilities,

		&Routes,
	);

	println!(
		"manifest {} \\ included {} forbidden {}",

		Manifest.Composition,

		Manifest.Included.len(),

		Manifest.Forbidden.len()
	);

	for Each in Manifest.Included.iter().take(8) {
		println!("  included  {Each}");
	}

	for Each in Manifest.Forbidden.iter().take(12) {
		println!("  forbidden {Each}");
	}

	Ok(())
}

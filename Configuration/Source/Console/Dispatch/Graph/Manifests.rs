//! # Console::Dispatch::Graph::Manifests: Manifest rows
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `manifests`
//!   Console command: Manifest rows.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Manifest rows.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	for Each in Store::Build::Manifest::Read(&Path)? {
		println!(
			"{:<16} included {} forbidden {}",

			Each.Composition,

			Each.Included.len(),

			Each.Forbidden.len()
		);
	}

	Ok(())
}

use std::path::Path;

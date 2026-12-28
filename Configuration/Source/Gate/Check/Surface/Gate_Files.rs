//! # Gate::Check::Surface::Gate_Files: Walk `Dir` recursively and call `Each` with the path relative to `Root` and
//!
//! ## Contract
//!
//! - `Fn`: Walk `Dir` recursively and call `Each` with the path relative to
//!   `Root` and
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Walk `Dir` recursively and call `Each` with the path relative to `Root` and
/// the file bytes.
pub fn Fn(
	Root:&std::path::Path,

	Dir:&std::path::Path,

	Each:&mut impl FnMut(String, Vec<u8>),
) -> Result<(), String> {

	let Entries = match std::fs::read_dir(Dir) {
		Ok(Entries) => Entries,

		Err(_) => return Ok(()),
	};

	for Entry in Entries.flatten() {
		let At = Entry.path();

		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if File_Type.is_dir() {
			crate::Gate::Check::Surface::Gate_Files::Fn(Root, &At, Each)?;

			continue;
		}

		let Relative =
			At.strip_prefix(Root).unwrap_or(&At).to_string_lossy().into_owned();

		if let Ok(Bytes) = std::fs::read(&At) {
			Each(Relative, Bytes);
		}
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

//! # Gate::Check::Surface::Internal::Gate_Files: walk `Dir` recursively and call `Each` with the path relative to `Root` and the file bytes
//!
//! ## Contract
//!
//! - `Fn`: walk `Dir` recursively and call `Each` with the path relative to
//!   `Root` and the file bytes.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Walk `Dir` recursively and call `Each` with the path relative to `Root` and
/// the file bytes.
pub fn Fn(
	Root: &std::path::Path,

	Dir: &std::path::Path,

	Each: &mut impl FnMut(String, Vec<u8>),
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
			crate::Gate::Check::Surface::Internal::Gate_Files::Fn(Root, &At, Each)?;

			continue;
		}

		let Relative = Hosted::Path::Relative_Or::Fn(Root, &At);

		if let Ok(Bytes) = std::fs::read(&At) {
			Each(Relative, Bytes);
		}
	}

	Ok(())
}

use std::path::Path;

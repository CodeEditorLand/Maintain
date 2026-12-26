//! # Verify::Replay::Walk: add every file below one directory to a map
//!
//! ## Contract
//!
//! - `Fn(Base, One, Into)`: adds every file below `One` to `Into`, keyed by its
//!   path relative to `Base` with `\\` normalised to `/`.
//!
//! ## Limits
//!
//! - Recurses into directories; a read failure is `Fault::Enum::Read`.

/// Add every file below `One` to `Into`, keyed by its path relative to
/// `Base` with `\\` normalised to `/`.
pub(in crate::Verify) fn Fn(
	Base:&Path,

	One:&Path,

	Into:&mut BBTreeMap<String, PathBuf>,
) -> Result<(), Fault::Enum> {

	let Entries = std::fs::read_dir(One).map_err(|Each| {
		Fault::Enum::Read(format!("{}: {Each}", One.display()))
	})?;

	for Each in Entries {
		let Each = Each.map_err(|Problem| {
			Fault::Enum::Read(format!("{}: {Problem}", One.display()))
		})?;

		let Path = Each.path();

		if Path.is_dir() {
			Fn(Base, &Path, Into)?;
		} else {
			let Relative = Path
				.strip_prefix(Base)
				.unwrap_or(&Path)
				.to_string_lossy()
				.replace('\\', "/");

			Into.insert(Relative, Path);
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use super::super::Fault;

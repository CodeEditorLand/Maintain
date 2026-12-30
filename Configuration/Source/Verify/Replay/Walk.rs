//! # Verify::Replay::Walk: add every file below one directory to a map
//!
//! ## Contract
//!
//! - `Fn(Base, One, Into)`: adds every file below `One` to `Into`, keyed by its
//!   path relative to `Base` with `\\` normalised to `/`.
//!
//! ## Limits
//!
//! - A read failure is `Fault::Enum::Read` through
//!   `Hosted::Walk::FilesAnyResult`.

/// Add every file below `One` to `Into`, keyed by its path relative to
/// `Base` with `\\` normalised to `/`.
pub(in crate::Verify) fn Fn(
	Base:&Path,

	One:&Path,

	Into:&mut BBTreeMap<String, PathBuf>,
) -> Result<(), Fault::Enum> {
	for Path in
		Hosted::Walk::FilesAnyResult::Fn(One, &[]).map_err(Fault::Enum::Read)?
	{
		let Relative = Hosted::Path::Slash::Fn(
			&Path.strip_prefix(Base).unwrap_or(&Path).to_string_lossy(),
		);

		Into.insert(Relative, Path);
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use super::super::Fault;

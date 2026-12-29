//! # Script::Build::Marker::Directory::Remove: Remove one directory, when it is present.

/// Remove one directory, when it is present.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> Type<()> {
	if !At.exists() {
		return Ok(());
	}

	println!("marker\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_dir_all(At).map_err(Enum::IO),
	}
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Enum, Result::Type};

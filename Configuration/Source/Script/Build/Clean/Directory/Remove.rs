//! # Script::Build::Clean::Directory::Remove: Remove one directory, when it is present.

/// Remove one directory, when it is present.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> Type<()> {
	if !At.is_dir() {
		return Ok(());
	}

	println!("clean\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_dir_all(At).map_err(Enum::IO),
	}
}

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

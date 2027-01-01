//! # Script::Build::Clean::Directory::Remove: Remove one directory, when it is present.

/// Remove one directory, when it is present.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> ErrorResultType<()> {

	if !At.is_dir() {
		return Ok(());
	}

	println!("clean\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_dir_all(At).map_err(RuntimeErrorEnum::IO),
	}
}

use std::{
	fs,
	path::Path,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

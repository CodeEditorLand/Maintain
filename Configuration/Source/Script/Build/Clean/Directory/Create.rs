//! # Script::Build::Clean::Directory::Create: Recreate one directory `tonic-prost` needs to exist.

/// Recreate one directory `tonic-prost` needs to exist.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> ErrorResultType<()> {

	println!("clean\tcreate\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::create_dir_all(At).map_err(RuntimeErrorEnum::IO),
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

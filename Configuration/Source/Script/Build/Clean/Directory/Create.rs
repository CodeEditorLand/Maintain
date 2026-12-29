//! # Script::Build::Clean::Directory::Create: Recreate one directory `tonic-prost` needs to exist.

/// Recreate one directory `tonic-prost` needs to exist.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> Type<()> {
	println!("clean\tcreate\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::create_dir_all(At).map_err(Enum::IO),
	}
}

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

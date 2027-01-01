//! # Script::Build::Marker::Directory::Create: Create one directory, when it is absent.

/// Create one directory, when it is absent.
pub(crate) fn Fn(At: &Path, DryRun: bool) -> ErrorResultType<()> {
	println!("marker\tcreate\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::create_dir_all(At).map_err(RuntimeErrorEnum::IO),
	}
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

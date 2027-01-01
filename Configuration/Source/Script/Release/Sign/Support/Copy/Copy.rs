//! # Script::Release::Sign::Support::Copy::Copy: Copy one file, creating its parent directory.

/// Copy one file, creating its parent directory.
pub(crate) fn Fn(From:&Path, To:&Path, DryRun:bool) -> ErrorResultType<()> {

	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => {
			match To.parent() {
				Some(Parent) => {
					fs::create_dir_all(Parent)?;
				},

				None => {},
			}

			fs::copy(From, To).map(|_| ()).map_err(RuntimeErrorEnum::IO)
		},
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

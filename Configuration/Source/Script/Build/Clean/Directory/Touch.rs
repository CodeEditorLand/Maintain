//! # Script::Build::Clean::Directory::Touch: Bump one file's modification time.

/// Bump one file's modification time.
pub(crate) fn Fn(At: &Path, DryRun: bool) -> ErrorResultType<()> {
	println!("clean\ttouch\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => {
			fs::OpenOptions::new()
				.write(true)
				.open(At)
				.map_err(RuntimeErrorEnum::IO)?
				.set_modified(Hosted::Time::System_Clock::System_Clock::System_Time_Now())
				.map_err(RuntimeErrorEnum::IO)
		},
	}
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

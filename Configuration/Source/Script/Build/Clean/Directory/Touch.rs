//! # Script::Build::Clean::Directory::Touch: Bump one file's modification time.

/// Bump one file's modification time.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> Type<()> {
	println!("clean\ttouch\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => {
			fs::OpenOptions::new()
				.write(true)
				.open(At)
				.map_err(Enum::IO)?
				.set_modified(Hosted::Time::System_Clock::System_Time_Now())
				.map_err(Enum::IO)
		},
	}
}

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;

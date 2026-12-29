//! # Script::Release::Sign::Support::Copy::CopyTree: Copy one tree, creating every parent directory.

/// Copy one tree, creating every parent directory.
pub(crate) fn Fn(From:&Path, To:&Path, DryRun:bool) -> Type<()> {
	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => {
			crate::Script::Release::Sign::Support::Copy::CopyEach::Fn(From, To)
		},
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;

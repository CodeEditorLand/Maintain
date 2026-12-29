//! # Script::Release::Sign::Support::Command::Run: Run one program through the command seam, or print it in a dry run.

/// Run one program through the command seam, or print it in a dry run.
pub(crate) fn Fn(
	LandRoot:&Path,

	Program:&str,

	Args:&[String],

	DryRun:bool,
) -> Type<()> {
	crate::Script::Release::Sign::Support::Command::Run_Redacted::Fn(
		LandRoot,
		Program,
		Args,
		&[],
		DryRun,
	)
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;

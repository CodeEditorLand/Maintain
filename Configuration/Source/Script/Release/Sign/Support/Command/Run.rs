//! # Script::Release::Sign::Support::Command::Run: Run one program through the command seam, or print it in a dry run.

/// Run one program through the command seam, or print it in a dry run.
pub(crate) fn Fn(
	LandRoot:&Path,

	Program:&str,

	Args:&[String],

	DryRun:bool,
) -> ErrorResultType<()> {

	crate::Script::Release::Sign::Support::Command::Run_Redacted::Fn(
		LandRoot,

		Program,

		Args,

		&[],

		DryRun,
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Command;

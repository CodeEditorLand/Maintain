//! # Script::Release::Sign::Verify::Strip: The `xattr -cr` step the shell ran before signing.

/// The `xattr -cr` step the shell ran before signing.
pub(crate) fn Fn(LandRoot:&Path, App:&Path, DryRun:bool) -> Type<()> {
	crate::Script::Release::Sign::Support::Command::Run::Fn(
		LandRoot,
		"xattr",
		&["-cr".to_string(), App.display().to_string()],
		DryRun,
	)
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;

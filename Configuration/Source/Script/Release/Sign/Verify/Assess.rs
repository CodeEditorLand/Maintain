//! # Script::Release::Sign::Verify::Assess: The `spctl --assess` step a configured `gatekeeper_assess: true` asks for.

/// The `spctl --assess` step a configured `gatekeeper_assess: true` asks for.
pub(crate) fn Fn(LandRoot:&Path, App:&Path, DryRun:bool) -> Type<()> {
	crate::Script::Release::Sign::Support::Command::Run::Fn(
		LandRoot,
		"spctl",
		&[
			"--assess".to_string(),
			"--type".to_string(),
			"execute".to_string(),
			"--verbose".to_string(),
			App.display().to_string(),
		],
		DryRun,
	)
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;

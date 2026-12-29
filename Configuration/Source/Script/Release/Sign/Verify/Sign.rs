//! # Script::Release::Sign::Verify::Sign: The `codesign` step the shell ran.

/// The `codesign` step the shell ran.
pub(crate) fn Fn(
	LandRoot:&Path,

	Entitlements:&Path,

	App:&Path,

	Identity:&str,

	HardenedRuntime:bool,

	DryRun:bool,
) -> Type<()> {
	let mut Arguments:Vec<String> = vec![
		"--force".to_string(),
		"--deep".to_string(),
		"--sign".to_string(),
		Identity.to_string(),
		"--entitlements".to_string(),
		Entitlements.display().to_string(),
	];

	if HardenedRuntime {
		Arguments.push("--options".to_string());

		Arguments.push("runtime".to_string());
	}

	Arguments.push(App.display().to_string());

	crate::Script::Release::Sign::Support::Command::Run::Fn(
		LandRoot, "codesign", &Arguments, DryRun,
	)
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;

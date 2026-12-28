//! # Build::Driver::Export::Distribution::Verify_Command: Run one verification program and refuse a non-zero exit, naming the

/// Run one verification program and refuse a non-zero exit, naming the
/// setting that asked for the check.
pub(crate) fn Fn(
	Context:&Context,

	Setting:&str,

	Program:&str,

	Args:&[&str],
) -> Result<(), String> {

	let Done = crate::Runtime::Command::Run::Fn(Program, Args, &Context.Root)
		.map_err(|Cause| {
		format!("{Setting} but {Program} could not run: {Cause}")
	})?;

	if Done.Code != 0 {
		return Err(format!(
			"{Setting} but `{Program} {}` exited {}: {}",

			Args.join(" "),

			Done.Code,

			Done.Stderr.trim()
		));
	}

	Ok(())
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
			Find_App::Fn as Find_App,
			Find_Files::Fn as Find_Files,
			NonEmpty::Fn as NonEmpty,
			Tier::Fn as Tier,
		},
		Contract::Context::Struct as Context,
		Distribution::{
			Updater_Manifest::Fn as Updater_Manifest,
			Verify_Distribution::Fn as Verify_Distribution,
		},
		Hook::{
			Build::Fn as Build,
			Compile::Fn as Compile,
			Derive::Fn as Derive,
			Package::Fn as Package,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Stage::Fn as Stage,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Store::{
			Absent::Fn as Absent,
			Locked::Fn as Locked,
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Verify_Command;

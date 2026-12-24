//! # Build::Driver::Export::Distribution::Verify_Command: Run one verification program and refuse a non-zero exit, naming the

use std::{collections::HashMap, path::PathBuf};
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Verify_Command;
use crate::Build::Driver::Export::Contract::Context::Struct as Context;
use crate::Build::Driver::Export::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Export::Hook::Derive::Fn as Derive;
use crate::Build::Driver::Export::Hook::Compile::Fn as Compile;
use crate::Build::Driver::Export::Hook::Stage::Fn as Stage;
use crate::Build::Driver::Export::Hook::Build::Fn as Build;
use crate::Build::Driver::Export::Hook::Package::Fn as Package;
use crate::Build::Driver::Export::Bundle::NonEmpty::Fn as NonEmpty;
use crate::Build::Driver::Export::Bundle::Distribution_Configured::Fn as Distribution_Configured;
use crate::Build::Driver::Export::Bundle::Tier::Fn as Tier;
use crate::Build::Driver::Export::Bundle::Bundle_Path::Fn as Bundle_Path;
use crate::Build::Driver::Export::Bundle::Find_App::Fn as Find_App;
use crate::Build::Driver::Export::Bundle::Find_Files::Fn as Find_Files;
use crate::Build::Driver::Export::Distribution::Updater_Manifest::Fn as Updater_Manifest;
use crate::Build::Driver::Export::Distribution::Verify_Distribution::Fn as Verify_Distribution;
use crate::Build::Driver::Export::Store::Locked::Fn as Locked;
use crate::Build::Driver::Export::Store::Retry::Fn as Retry;
use crate::Build::Driver::Export::Store::Absent::Fn as Absent;
use crate::Build::Driver::Export::Store::Refresh_Derived::Fn as Refresh_Derived;
use crate::Build::Driver::Export::Store::Refresh_Store::Fn as Refresh_Store;
use crate::Build::Driver::Export::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Export::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Export::Pipeline::Run::Fn as Run;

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

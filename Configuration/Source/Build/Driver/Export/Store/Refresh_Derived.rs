//! # Build::Driver::Export::Store::Refresh_Derived: Refresh the derived tables (`Cascade::Run`, `Key::Collect`,

/// Refresh the derived tables (`Cascade::Run`, `Key::Collect`,
/// `Store::Interface::Boundary::Derive` and write) when the knowledge store exists; `Ok(())`
/// when the store is current.
///
/// A store locked by another process (a running `Rest Server` or the parent
/// build holding it) is retried with bounded backoff; if it stays locked the
/// refresh is skipped with a note rather than failing the verify cascade.
///
/// # Errors
///
/// Returns a message naming the refresh step when a reducer, boundary derive
/// or boundary write fails for a reason other than the store lock.
pub(crate) fn Fn(
	Knowledge:&std::path::Path,
) -> Result<(), String> {
	if Absent(Knowledge) {
		return Ok(());
	}

	let Refresh = || -> Result<(), String> {
		Retry(|| Store::Flow::Reducer::Run::Fn(Knowledge, "Cascade::Run"))
			.map_err(|Cause| format!("verify cascade refresh: {Cause}"))?;

		Retry(|| Store::Flow::Reducer::Run::Fn(Knowledge, "Key::Collect"))
			.map_err(|Cause| format!("verify keys refresh: {Cause}"))?;

		let Boundaries = Retry(|| Store::Interface::Boundary::Derive(Knowledge))
			.map_err(|Cause| format!("verify boundary derive: {Cause}"))?;

		Retry(|| Store::Interface::Boundary::Write(Knowledge, &Boundaries))
			.map_err(|Cause| format!("verify boundary write: {Cause}"))?;

		Ok(())
	};

	match Refresh() {
		Ok(()) => Ok(()),

		Err(Cause) if Locked(&Cause) => {
			eprintln!("note: derived refresh skipped, store locked: {Cause}");

			Ok(())
		},

		Err(Cause) => Err(Cause),
	}
}

use std::{collections::HashMap, path::PathBuf};
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Refresh_Derived;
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
use crate::Build::Driver::Export::Distribution::Verify_Command::Fn as Verify_Command;
use crate::Build::Driver::Export::Distribution::Updater_Manifest::Fn as Updater_Manifest;
use crate::Build::Driver::Export::Distribution::Verify_Distribution::Fn as Verify_Distribution;
use crate::Build::Driver::Export::Store::Locked::Fn as Locked;
use crate::Build::Driver::Export::Store::Retry::Fn as Retry;
use crate::Build::Driver::Export::Store::Absent::Fn as Absent;
use crate::Build::Driver::Export::Store::Refresh_Store::Fn as Refresh_Store;
use crate::Build::Driver::Export::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Export::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Export::Pipeline::Run::Fn as Run;

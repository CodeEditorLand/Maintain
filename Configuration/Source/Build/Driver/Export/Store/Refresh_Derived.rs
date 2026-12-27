//! # Build::Driver::Export::Store::Refresh_Derived: Refresh the derived tables (`Cascade::Run`, `Key::Collect`,

/// Refresh the derived tables (`Cascade::Run`, `Key::Collect`,
/// `Store::Interface::Boundary::Derive` and write) when the knowledge store
/// exists; `Ok(())` when the store is current.
///
/// A store locked by another process (a running `Rest Server` or the parent
/// build holding it) is retried with bounded backoff; if it stays locked the
/// refresh is skipped with a note rather than failing the verify cascade.
///
/// # Errors
///
/// Returns a message naming the refresh step when a reducer, boundary derive
/// or boundary write fails for a reason other than the store lock.
pub(crate) fn Fn(Knowledge:&std::path::Path) -> Result<(), String> {
	if Absent(Knowledge) {
		return Ok(());
	}

	let Refresh = || -> Result<(), String> {
		M!((Retry(|| Store::Flow::Reducer::Run::Fn(Knowledge, "Cascade::Run"))) |> Context("verify cascade refresh"))?;

		M!((Retry(|| Store::Flow::Reducer::Run::Fn(Knowledge, "Key::Collect"))) |> Context("verify keys refresh"))?;

		let Boundaries =
			M!((Retry(|| Store::Interface::Boundary::Derive(Knowledge))) |> Context("verify boundary derive"))?;

		M!((Retry(|| Store::Interface::Boundary::Write(Knowledge, &Boundaries))) |> Context("verify boundary write"))?;

		Ok(())
	};

	match Refresh() {
		Ok(()) => Ok(()),

		Err(Cause) if Locked(&Cause) => {
			Hosted::BestEffort_Stderr!(
				"note: derived refresh skipped, store locked: {Cause}"
			);

			Ok(())
		},

		Err(Cause) => Err(Cause),
	}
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
			Verify_Command::Fn as Verify_Command,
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
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};
use self::Fn as Refresh_Derived;

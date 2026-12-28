//! # Build::Driver::Export::Pipeline::Run: Fold the export plan through `Store::Workflow::Procedure::Advance::Fn`: one handler call
//!
//! ## Contract
//!
//! - `Fn(Plan, Context)`: folds the export plan in order, marking `Ran` on a
//!   hook's `Ok`, `Refused` plus a stop on its `Err`, and refusing an unknown
//!   hook as `unknown export hook: <hook>`.
//! - With the opt-in `Reactor` Cargo feature and `LAND_REACTOR_BUILD_STAGES`
//!   truthy, the fold runs through one `Build::Coordinator` session
//!   (`Coordinator::Run_Export`): one ordered stage per plan step, each hook
//!   body on a blocking worker thread, `Advance` applied per settlement. The
//!   returned `(Steps, Result)` and error text are identical to the synchronous
//!   fold. Inside a Tokio runtime or when the current-thread runtime cannot be
//!   built, the synchronous fold below is the fallback.

/// Fold the export plan through `Store::Workflow::Procedure::Advance::Fn`: one
/// handler call per step in order, `Ran` on `Ok`, `Refused` plus a stop on
/// `Err`. Returns the steps folded so far and the first refusal, or `Ok(())`
/// when every step ran.
pub fn Fn(
	Plan:&[Store::Workflow::Step::Type],

	Context:&Context,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {

	#[cfg(feature = "Reactor")]
	{
		if crate::Build::Coordinator::Requested() {
			if let Some(Outcome) =
				crate::Build::Coordinator::Run_Export(Plan, Context)

			{
				return Outcome;
			}
		}
	}

	crate::Build::Driver::Procedure::Run::Fn(
		Plan,

		Context,

		Handler_For,

		"export",
	)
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
		Pipeline::Handler_For::Fn as Handler_For,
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

use self::Fn as Run;

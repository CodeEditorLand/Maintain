//! # Build::Driver::Export::Pipeline::Run: Fold the export plan through `Store::Workflow::Procedure::Advance::Fn`: one handler call

/// Fold the export plan through `Store::Workflow::Procedure::Advance::Fn`: one
/// handler call per step in order, `Ran` on `Ok`, `Refused` plus a stop on
/// `Err`. Returns the steps folded so far and the first refusal, or `Ok(())`
/// when every step ran.
pub fn Fn(
	Plan:&[Store::Workflow::Step::Type],

	Context:&Context,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {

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

//! # Build::Driver::Export::Hook::Verify: The `verify` hook: verify the pre-existing distribution artefacts a

/// The `verify` hook: verify the pre-existing distribution artefacts a
/// configured `binary` block asks for through `Verify_Distribution`, then
/// refresh the derived tables and run the store checks through
/// `Refresh_Store`, reporting the zero-diagnostic outcome.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	if Distribution_Configured(Context) {
		let Path = Bundle_Path(Context);

		Verify_Distribution(Context, &Path)?;
	}

	crate::Build::Driver::Procedure::Verify::Fn(&Context.Knowledge)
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

use self::Fn as Verify;

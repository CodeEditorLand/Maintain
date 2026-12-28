//! # Build::Driver::Export::Bundle::Tier: The bundle tier the `package` and `verify` hooks read.

/// The bundle tier the `package` and `verify` hooks read.
pub(crate) fn Fn(Context:&Context) -> &'static str {

	// A generated route profile carries its Cargo compiler profile in the
	// descriptor; the shared predicate prefers it over `NODE_ENV` for a known
	// profile and keeps the name/`NODE_ENV` fallback for a custom one.
	if crate::Build::Resolution::Profile_Descriptor::Is_Release(
		&Context.Profile,

		&Context.Environment,
	) {
		"release"
	} else {
		"debug"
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
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Tier;

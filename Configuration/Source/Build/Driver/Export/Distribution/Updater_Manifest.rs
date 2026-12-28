//! # Build::Driver::Export::Distribution::Updater_Manifest: The updater manifest path for the configured tier, when a bundle root

/// The updater manifest path for the configured tier, when a bundle root
/// exists.
pub(crate) fn Fn(Context:&Context) -> Option<PathBuf> {

	let Level = Tier(Context);

	[
		Context.Root.join(format!("Element/Mountain/Target/{Level}/bundle")),

		Context.Root.join(format!("Target/{Level}/bundle")),
	]
	.iter()
	.find(|Each| Each.is_dir())
	.map(|Each| Each.join("updater").join("latest.json"))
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

use self::Fn as Updater_Manifest;

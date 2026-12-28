//! # Build::Driver::Export::Bundle::Find_App: The first `.app` bundle at or directly inside `Path`.

/// The first `.app` bundle at or directly inside `Path`.
pub(crate) fn Fn(Path:&std::path::Path) -> Option<PathBuf> {

	if Path.extension().and_then(|Each| Each.to_str()) == Some("app")

		&& Path.is_dir()

	{
		return Some(Path.to_path_buf());
	}

	let Entries = std::fs::read_dir(Path).ok()?;

	let mut Apps:Vec<PathBuf> = Entries
		.filter_map(|Each| Each.ok())
		.map(|Each| Each.path())
		.filter(|Each| {
			Each.extension().and_then(|Each| Each.to_str()) == Some("app")
		})
		.collect();

	Apps.sort();

	Apps.into_iter().next()
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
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
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Find_App;

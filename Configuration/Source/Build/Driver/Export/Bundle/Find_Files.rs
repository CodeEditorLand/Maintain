//! # Build::Driver::Export::Bundle::Find_Files: Every regular file with one of `Extensions` at or directly inside `Path`,

/// Every regular file with one of `Extensions` at or directly inside `Path`,
/// sorted.
pub(crate) fn Fn(Path:&std::path::Path, Extensions:&[&str]) -> Vec<PathBuf> {

	let mut Files:Vec<PathBuf> = Vec::new();

	let Matches = |At:&std::path::Path| {
		At.extension().and_then(|Each| Each.to_str()).is_some_and(|Each| {
			Extensions
				.iter()
				.any(|Extension| Extension.eq_ignore_ascii_case(Each))
		})
	};

	if Path.is_file() {
		if Matches(Path) {
			Files.push(Path.to_path_buf());
		}
	} else if let Ok(Entries) = std::fs::read_dir(Path) {
		for Each in Entries.flatten() {
			let At = Each.path();

			if At.is_file() && Matches(&At) {
				Files.push(At);
			}
		}
	}

	Files.sort();

	Files
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
			Find_App::Fn as Find_App,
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

use self::Fn as Find_Files;

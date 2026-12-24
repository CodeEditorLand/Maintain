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
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Find_Files;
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
use crate::Build::Driver::Export::Distribution::Verify_Command::Fn as Verify_Command;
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

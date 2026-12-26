//! # Build::Driver::Export::Store::Refresh_Store: Refresh the derived tables through `Refresh_Derived` and run the store

/// Refresh the derived tables through `Refresh_Derived` and run the store
/// checks; `Ok(())` on no diagnostic, else the refusal naming the count and
/// the first diagnostic's check and subject.
///
/// # Errors
///
/// Returns the refresh failure, a check failure, or a message naming the
/// diagnostic count, check and subject when the store is not clean.
pub(crate) fn Fn(Knowledge:&std::path::Path) -> Result<(), String> {

	Refresh_Derived(Knowledge)?;

	let Diagnostics = match !Absent(Knowledge) {
		true => Store::Build::Check::Run::Fn(Knowledge)?,

		false => Vec::new(),
	};

	match Diagnostics.first() {
		Some(First) => {
			return Err(format!(
				"{} diagnostic(s) on the store: {} at {}",

				Diagnostics.len(),

				First.Check,

				First.Subject
			));
		},

		None => {},
	}

	Ok(())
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
			Refresh_Derived::Fn as Refresh_Derived,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Refresh_Store;

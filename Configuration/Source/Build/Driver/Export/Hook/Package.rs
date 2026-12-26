//! # Build::Driver::Export::Hook::Package: The `package` hook: digest the produced bundle - the server tree for the

/// The `package` hook: digest the produced bundle - the server tree for the
/// `web-browser` profile, the host's Mountain bundle (`.app` on macOS, the
/// installer directory on Windows and Linux) otherwise - and refuse an absent
/// artefact by path, a non-directory or empty artefact, and a configured
/// distribution artefact that cannot be verified on this host.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	let Path = Bundle_Path(Context);

	Verify_Distribution(Context, &Path)?;

	M!(Guard(Path.exists(), format!("bundle absent: {}", Path.display())));

	if !std::fs::metadata(&Path)
		.map_err(|Cause| {
			format!("bundle unreadable: {}: {Cause}", Path.display())
		})?
		.is_dir()

	{
		return Err(format!("bundle is not a directory: {}", Path.display()));
	}

	if std::fs::read_dir(&Path)
		.map_err(|Cause| {
			format!("bundle unreadable: {}: {Cause}", Path.display())
		})?
		.count()

		== 0
	{
		return Err(format!("bundle directory is empty: {}", Path.display()));
	}

	let Digest = Store::Runtime::Publish::Digest::Fn(&Path)?;

	Ok(Outcome {
		Command:String::from("Publish::Digest"),

		Digest,

		Gate:String::from("bundle present"),

		Receipt:String::new(),
	})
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

use self::Fn as Package;

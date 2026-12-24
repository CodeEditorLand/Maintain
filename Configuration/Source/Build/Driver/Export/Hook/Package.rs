//! # Build::Driver::Export::Hook::Package: The `package` hook: digest the produced bundle - the server tree for the

use std::{collections::HashMap, path::PathBuf};
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Package;
use crate::Build::Driver::Export::Contract::Context::Struct as Context;
use crate::Build::Driver::Export::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Export::Hook::Derive::Fn as Derive;
use crate::Build::Driver::Export::Hook::Compile::Fn as Compile;
use crate::Build::Driver::Export::Hook::Stage::Fn as Stage;
use crate::Build::Driver::Export::Hook::Build::Fn as Build;
use crate::Build::Driver::Export::Bundle::NonEmpty::Fn as NonEmpty;
use crate::Build::Driver::Export::Bundle::Distribution_Configured::Fn as Distribution_Configured;
use crate::Build::Driver::Export::Bundle::Tier::Fn as Tier;
use crate::Build::Driver::Export::Bundle::Bundle_Path::Fn as Bundle_Path;
use crate::Build::Driver::Export::Bundle::Find_App::Fn as Find_App;
use crate::Build::Driver::Export::Bundle::Find_Files::Fn as Find_Files;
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

/// The `package` hook: digest the produced bundle - the server tree for the
/// `web-browser` profile, the host's Mountain bundle (`.app` on macOS, the
/// installer directory on Windows and Linux) otherwise - and refuse an absent
/// artefact by path, a non-directory or empty artefact, and a configured
/// distribution artefact that cannot be verified on this host.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Path = Bundle_Path(Context);

	Verify_Distribution(Context, &Path)?;

	M!(Guard(Path.exists(), format!("bundle absent: {}", Path.display())));

	let Metadata = std::fs::metadata(&Path).map_err(|Cause| {
		format!("bundle unreadable: {}: {Cause}", Path.display())
	})?;

	if !Metadata.is_dir() {
		return Err(format!("bundle is not a directory: {}", Path.display()));
	}

	let Entries = std::fs::read_dir(&Path).map_err(|Cause| {
		format!("bundle unreadable: {}: {Cause}", Path.display())
	})?;

	if Entries.count() == 0 {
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

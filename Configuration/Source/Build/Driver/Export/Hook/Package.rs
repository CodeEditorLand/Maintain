//! # Build::Driver::Export::Hook::Package: The `package` hook: digest the produced bundle - the server tree for the

/// The `package` hook: digest the produced bundle - the server tree for the
/// `web-browser` profile, the host's Mountain bundle (`.app` on macOS, the
/// installer directory on Windows and Linux) otherwise - and refuse an absent
/// artefact by path, a non-directory or empty artefact, and a configured
/// distribution artefact that cannot be verified on this host. When the build
/// requested `--Package`, the hook then stages the canonical plan the build
/// CLI resolved (`Context.Plan`, including any configured profile variation)
/// through `Build::Package::Stage::Stage_Package` (derive -> copy -> manifest
/// -> atomic write -> verify) and reports the verified package manifest
/// digest.
///
/// A Tauri profile built with `--no-bundle` produces no installer directory:
/// its portable artefact is the host `Mountain` executable (with the copied
/// resource map beside it) in the Cargo target directory. That branch digests
/// the executable, still refuses configured distribution settings, and never
/// applies to a build that did not ask Tauri to skip bundling.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Baseline = Digest_Bundle(Context)?;

	if !Context.Package.Requested {
		return Ok(Baseline);
	}

	let Plan = Context.Plan.as_ref().ok_or_else(|| {
		format!(
			"package hook for {} requires the resolved build plan",
			Context.Profile
		)
	})?;

	let Staged = crate::Build::Package::Stage::Stage_Package(
		&Context.Root,
		Plan,
		&Context.Environment,
		&Context.Package,
	)
	.map_err(|Why| format!("package stage for {}: {Why}", Plan.Profile))?;

	Ok(Outcome {
		Command:String::from("Build::Package::Stage"),

		Digest:Staged.Manifest_SHA256,

		Gate:String::from("portable package verified"),

		Receipt:Baseline.Receipt,
	})
}

/// Digest the produced bundle or portable executable without materializing a
/// package.
fn Digest_Bundle(Context:&Context) -> Result<Outcome, String> {
	if Context.Profile != "web-browser" && No_Bundle(Context) {
		return Portable(Context);
	}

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

/// Whether the build asked Tauri to skip installer bundling (`--no-bundle`).
fn No_Bundle(Context:&Context) -> bool {
	Context.BuildArgs.iter().any(|Each| Each == "--no-bundle")
}

/// The portable application binary a `--no-bundle` Tauri build leaves in the
/// Cargo target directory, next to the copied resource map: `Mountain` with
/// the host executable suffix. The shared artefact locator prefers the
/// workspace target; a standalone crate build writes under
/// `Element/Mountain/Target`.
fn Portable_Path(Context:&Context) -> PathBuf {
	let Level = Tier(Context);

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	crate::Build::Driver::Export::Bundle::Target_Artifact::Fn(
		&Context.Root,
		Level,
		&[Binary],
		|Each| Each.is_file(),
	)
}

/// Digest the portable application a `--no-bundle` Tauri build produced: the
/// host `Mountain` executable next to its copied resource map, not an NSIS,
/// MSI, `.app`, deb, rpm or AppImage installer the build was told to skip.
/// Configured distribution settings are still refused because a portable
/// build produces no installer to verify.
fn Portable(Context:&Context) -> Result<Outcome, String> {
	if Distribution_Configured(Context) {
		return Err(String::from(
			"--no-bundle: binary distribution settings are configured but a \
			 portable build produces no installer to verify; rebuild without \
			 --no-bundle",
		));
	}

	let Path = Portable_Path(Context);

	M!(Guard(
		Path.exists(),
		format!("portable app absent: {}", Path.display())
	));

	let Metadata = std::fs::metadata(&Path).map_err(|Cause| {
		format!("portable app unreadable: {}: {Cause}", Path.display())
	})?;

	if !Metadata.is_file() {
		return Err(format!("portable app is not a file: {}", Path.display()));
	}

	if Metadata.len() == 0 {
		return Err(format!("portable app is empty: {}", Path.display()));
	}

	let Digest = Store::Runtime::Publish::Digest::Fn(&Path)?;

	Ok(Outcome {
		Command:String::from("Publish::Digest"),

		Digest,

		Gate:String::from("portable app present (--no-bundle)"),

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

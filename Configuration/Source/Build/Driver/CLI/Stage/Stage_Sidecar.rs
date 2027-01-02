//! # Build::Driver::CLI::Stage::Stage_Sidecar: stage the selected Node.js sidecar under `Element/Mountain/Binary` for Tauri's `bundle.externalBin` (`Binary/node`)

/// Stage the selected Node.js sidecar under `Element/Mountain/Binary` for
/// Tauri's `bundle.externalBin` (`Binary/node`). The staged name carries the
/// target triple and the host executable suffix, matching what Tauri's
/// resource resolver probes before Cargo compiles Mountain.
pub(crate) fn Fn(
	Root: &std::path::Path,

	Environment: &BBTreeMap<String, String>,
) -> ErrorResultType<()> {
	let Triple = ::BuildTarget::Detect::Fn().map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"cannot detect target triple: {Cause}"
		))
	})?;

	let Version = ::BuildTarget::Node::Resolve::Fn(
		Root,
		&Triple,
		Environment
			.get(crate::Configuration::Profile::CLI::Merge::Flags::Node_Version_Key)
			.map(String::as_str),
	)
	.map_err(RuntimeErrorEnum::Refused)?;

	let Source = ::BuildTarget::Node::Executable::Fn(Root, &Triple, &Version);

	if !Source.is_file() {
		return Err(RuntimeErrorEnum::Refused(format!(
			"Node sidecar {Version} is not provisioned at {}; populate \
			 Element/SideCar/{Triple}/NODE/{Version} before building",
			Source.display()
		)));
	}

	let Directory = Root.join("Element/Mountain/Binary");

	std::fs::create_dir_all(&Directory).map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"cannot create sidecar staging directory {}: {Cause}",
			Directory.display()
		))
	})?;

	let Destination = Directory
		.join(format!("node-{Triple}{}", std::env::consts::EXE_SUFFIX));

	// `tauri-build` removes the destination sidecar with `unwrap()` before
	// copying the staged one. Clear any stale workspace-target copy here so a
	// rebuild (or a briefly locked previous artifact) reports a clear error
	// instead of panicking inside the build script.
	for Tier in ["debug", "release"] {
		let Stale = Root
			.join("Target")
			.join(Tier)
			.join(format!("node{}", std::env::consts::EXE_SUFFIX));

		if Stale.is_file() {
			std::fs::remove_file(&Stale).map_err(|Cause| {
				RuntimeErrorEnum::Refused(format!(
					"cannot remove stale bundled sidecar {}: {Cause}",
					Stale.display()
				))
			})?;
		}
	}

	std::fs::copy(&Source, &Destination).map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"cannot stage Node sidecar {} to {}: {Cause}",
			Source.display(),
			Destination.display()
		))
	})?;

	#[cfg(not(target_os = "windows"))]
	{
		let mut Permission = std::fs::metadata(&Destination)
			.map_err(|Cause| {
				RuntimeErrorEnum::Refused(format!(
					"cannot read staged sidecar {}: {Cause}",
					Destination.display()
				))
			})?
			.permissions();

		Permission.set_mode(0o755);

		std::fs::set_permissions(&Destination, Permission).map_err(
			|Cause| {
				RuntimeErrorEnum::Refused(format!(
					"cannot mark staged sidecar executable {}: {Cause}",
					Destination.display()
				))
			},
		)?;

		use std::os::unix::fs::PermissionsExt;
	}

	println!("Staged Node sidecar {Version} -> {}", Destination.display());

	Ok(())
}

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use self::Fn as Stage_Sidecar;

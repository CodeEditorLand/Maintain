//! # Build::Driver::CLI::Stage::Stage_Sidecar: Stage the selected Node.js sidecar under `Element/Mountain/Binary` for

/// Stage the selected Node.js sidecar under `Element/Mountain/Binary` for
/// Tauri's `bundle.externalBin` (`Binary/node`). The staged name carries the
/// target triple and the host executable suffix, matching what Tauri's
/// resource resolver probes before Cargo compiles Mountain.
pub(crate) fn Fn(
	Root:&std::path::Path,

	Environment:&HashMap<String, String>,
) -> Type<()> {
	let Version = Environment
		.get("NODE_VERSION")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			Enum::Refused(
				"NODE_VERSION is not set; cannot stage the Node sidecar"
					.to_string(),
			)
		})?;

	let Triple = crate::Build::Contract::Target::Detect::Fn().map_err(|Cause| {
		Enum::Refused(format!("cannot detect target triple: {Cause}"))
	})?;

	let Source = Root
		.join("Element/SideCar")
		.join(&Triple)
		.join("NODE")
		.join(Version)
		.join(if cfg!(windows) { "node.exe" } else { "bin/node" });

	if !Source.is_file() {
		return Err(Enum::Refused(format!(
			"Node sidecar {Version} is not provisioned at {}; populate \
			 Element/SideCar/{Triple}/NODE/{Version} before building",
			Source.display()
		)));
	}

	let Directory = Root.join("Element/Mountain/Binary");

	std::fs::create_dir_all(&Directory).map_err(|Cause| {
		Enum::Refused(format!(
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
				Enum::Refused(format!(
					"cannot remove stale bundled sidecar {}: {Cause}",
					Stale.display()
				))
			})?;
		}
	}

	std::fs::copy(&Source, &Destination).map_err(|Cause| {
		Enum::Refused(format!(
			"cannot stage Node sidecar {} to {}: {Cause}",
			Source.display(),
			Destination.display()
		))
	})?;

	#[cfg(not(target_os = "windows"))]
	{
		let mut Permission = std::fs::metadata(&Destination)
			.map_err(|Cause| {
				Enum::Refused(format!(
					"cannot read staged sidecar {}: {Cause}",
					Destination.display()
				))
			})?
			.permissions();

		Permission.set_mode(0o755);

		std::fs::set_permissions(&Destination, Permission).map_err(
			|Cause| {
				Enum::Refused(format!(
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

use std::{collections::HashMap, path::PathBuf};
use colored::Colorize;
use crate::{
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use self::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Publish_Environment::Fn as Publish_Environment;
use crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Environment::Web::Fn as Web;
use crate::Build::Driver::CLI::Stage::Server::Fn as Server;
use crate::Build::Driver::CLI::Stage::Prepare::Fn as Prepare;
use crate::Build::Driver::CLI::Compile::Compile_Cocoon::Fn as Compile_Cocoon;
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;

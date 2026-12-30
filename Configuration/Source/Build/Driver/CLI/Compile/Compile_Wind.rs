//! # Build::Driver::CLI::Compile::Compile_Wind: Compile Wind (Rest compile + tsc) so its `Target/IPC` tables are current

/// Compile Wind (Rest compile + tsc) so its `Target/IPC` tables are current
/// before any consumer (Rest tree, polyfill bundle) reads them.
pub(crate) fn Fn(
	Root:&std::path::Path,

	Environment:&HashMap<String, String>,

	Release:bool,
) -> Type<()> {
	let WindDirectory = Root.join("Element/Wind");

	// Same child `PATH` rule as Cocoon: host separator and the resolved shell
	// directory, never a literal `:`.
	let WindPath = ::Runtime::Shell::Environment::Path::Fn(&[WindDirectory
		.join("node_modules")
		.join(".bin")]);

	// The script and the package scripts it starts use `Rest` (through
	// `RestBinary` or `../../Target/debug/Rest`); pass the host-suffixed
	// resolved binary so Windows does not need a bare `Rest` on `PATH`.
	let RestBinary = match Environment.get("RestBinary") {
		Some(Value) => Value.clone(),

		None => {
			Spatial::Path::Slash::Fn(&Constructive::Requirement::Binary::Fn(
				"Rest", Root, Release,
			))
		},
	};

	let WindStatus =
		std::process::Command::new(::Runtime::Shell::Resolve::Program::Fn())
			.arg("Source/prepublishOnly.sh")
			.current_dir(&WindDirectory)
			.envs(
				Environment
					.iter()
					.map(|(Key, Value)| (Key.clone(), Value.clone())),
			)
			.env("RestBinary", RestBinary)
			.env("PATH", WindPath)
			.status()
			.map_err(|Cause| {
				Enum::Command(format!("wind prepublishOnly: {Cause}"))
			})?;

	if !WindStatus.success() {
		return Err(Enum::Refused(format!(
			"wind prepublishOnly failed: {WindStatus}"
		)));
	}

	Ok(())
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command::Stream;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use self::Fn as Compile_Wind;

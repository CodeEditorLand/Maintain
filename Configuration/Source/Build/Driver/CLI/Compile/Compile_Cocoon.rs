//! # Build::Driver::CLI::Compile::Compile_Cocoon: Build Cocoon's bootstrap bundle when the route spawns the Cocoon extension

/// Build Cocoon's bootstrap bundle when the route spawns the Cocoon extension
/// host (`ExtensionHost` is `CocoonNode` or `CocoonInProcess`), so a fresh
/// build produces
/// `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` before Tauri
/// packages the `Cocoon/` resources.
pub(crate) fn Fn(
	Root:&std::path::Path,

	Environment:&BBTreeMap<String, String>,

	Release:bool,
) -> Type<()> {
	let Preset_Name = Environment
		.get("LandPreset")
		.cloned()
		.filter(|Each| !Each.trim().is_empty())
		.unwrap_or_else(|| String::from("Sidecar"));

	if !matches!(
		crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
			Root,
			&Preset_Name
		)?
		.ok_or_else(|| {
			Enum::Refused(format!(
				"cocoon: no route preset `{Preset_Name}` for the extension host"
			))
		})?
		.ExtensionHost
		.as_str(),
		"CocoonNode" | "CocoonInProcess"
	) {
		return Ok(());
	}

	let CocoonDirectory = Root.join("Element/Cocoon");

	let Script = CocoonDirectory.join("Source/prepublishOnly.sh");

	if !Script.is_file() {
		return Err(Enum::Refused(format!(
			"cocoon: missing {}",
			Script.display()
		)));
	}

	// Build the child `PATH` with the host separator (`std::env::join_paths`)
	// and prepend the resolved POSIX shell's directory, so a plain
	// cmd/PowerShell host without Git for Windows on `PATH` can still run the
	// script and the package scripts it starts.
	let CocoonPath = ::Runtime::Shell::Environment::Path::Fn(&[
		CocoonDirectory.join("node_modules").join(".bin"),
		Root.join("node_modules").join(".bin"),
	]);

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

	let Status =
		std::process::Command::new(::Runtime::Shell::Resolve::Program::Fn())
			.arg("Source/prepublishOnly.sh")
			.current_dir(&CocoonDirectory)
			.envs(
				Environment
					.iter()
					.map(|(Key, Value)| (Key.clone(), Value.clone())),
			)
			.env("RestBinary", RestBinary)
			.env("PATH", CocoonPath)
			.status()
			.map_err(|Cause| {
				Enum::Command(format!("cocoon prepublishOnly: {Cause}"))
			})?;

	if !Status.success() {
		return Err(Enum::Refused(format!(
			"cocoon prepublishOnly failed: {Status}"
		)));
	}

	Ok(())
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use colored::Colorize;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command::Stream;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Wind::Fn as Compile_Wind,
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
use self::Fn as Compile_Cocoon;

//! # Build::Driver::CLI::Compile::Compile_Cocoon: Build Cocoon's bootstrap bundle when the route spawns the Cocoon extension

/// Build Cocoon's bootstrap bundle when the route spawns the Cocoon extension
/// host (`ExtensionHost` is `CocoonNode` or `CocoonInProcess`), so a fresh
/// build produces
/// `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` before Tauri
/// packages the `Cocoon/` resources.
pub(crate) fn Fn(
	Root:&std::path::Path,

	Environment:&HashMap<String, String>,

	Release:bool,
) -> Type<()> {
	let Preset_Name = Environment
		.get("LandPreset")
		.cloned()
		.filter(|Each| !Each.trim().is_empty())
		.unwrap_or_else(|| String::from("Sidecar"));

	if !matches!(
		crate::Build::Resolution::Route::Preset::Preset_Row::Fn(Root, &Preset_Name)?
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
	let CocoonPath = crate::Runtime::Shell::Environment::Path::Fn(&[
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

	let Status = std::process::Command::new(crate::Runtime::Shell::Resolve::Program::Fn())
		.arg("Source/prepublishOnly.sh")
		.current_dir(&CocoonDirectory)
		.envs(
			Environment.iter().map(|(Key, Value)| (Key.clone(), Value.clone())),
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

use self::Fn as Compile_Cocoon;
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
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;

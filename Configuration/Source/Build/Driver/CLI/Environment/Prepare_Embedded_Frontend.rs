//! # Build::Driver::CLI::Environment::Prepare_Embedded_Frontend: Build the Sky pages and materialize the embedded frontend before Tauri

/// Build the Sky pages and materialize the embedded frontend before Tauri
/// validates `frontendDist` (`Target/frontend`). `Maintain Run`'s Tauri dev
/// path calls this before `pnpm tauri dev`; `Maintain Build` performs the same
/// steps with its full child environment.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,

	Environment:&HashMap<String, String>,

	IsDebug:bool,
) -> Type<()> {
	let MaintainBinary =
		Constructive::Requirement::Binary::Fn("Maintain", LandRoot, !IsDebug);

	let StoreBinary =
		Constructive::Requirement::Binary::Fn("Store", LandRoot, !IsDebug);

	let RestBinary =
		Constructive::Requirement::Binary::Fn("Rest", LandRoot, !IsDebug);

	let mut Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Pairs.push(("MaintainBinary", MaintainBinary.as_str()));

	Pairs.push(("StoreBinary", StoreBinary.as_str()));

	Pairs.push(("RestBinary", RestBinary.as_str()));

	Pairs.push(("MAINTAIN_CLI_MERGED", "true"));

	// With `LAND_REACTOR_BUILD=1`, the frontend cache skips the Sky pages build
	// and the materialization when the fingerprint and the recorded outputs
	// still match, and repairs only the materialization when the Sky pages are
	// intact. With the env unset this runs the unchanged stage directly.
	crate::Build::Transaction::Frontend::Run::Fn(
		LandRoot,
		Environment,
		Some(std::path::Path::new(&MaintainBinary)),
		|| {
			println!("\nPreparing Sky pages and embedded frontend...");

			let SkyArgs = [
				"run",
				"prepublishOnly",
				"--filter=@codeeditorland/sky",
				"--force",
			];

			let SkyCode = Stream::Fn("pnpm", &SkyArgs, LandRoot, &Pairs)
				.map_err(|Cause| {
					Enum::Command(format!("Failed to build Sky pages: {Cause}"))
				})?;

			if SkyCode != 0 {
				return Err(Enum::Command(format!(
					"Sky pages build failed with exit code: {SkyCode}"
				)));
			}

			crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn(
				LandRoot,
			)
			.map_err(|Cause| {
				Enum::Refused(format!("frontend preparation: {Cause}"))
			})
		},
		|| {
			crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn(
				LandRoot,
			)
			.map_err(|Cause| {
				Enum::Refused(format!("frontend preparation: {Cause}"))
			})
		},
	)
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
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
use ::Runtime::Command::Stream;
use self::Fn as Prepare_Embedded_Frontend;

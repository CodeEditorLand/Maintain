//! # Build::Driver::CLI::Environment::Prepare_Embedded_Frontend: Build the Sky pages and materialize the embedded frontend before Tauri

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

use self::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Publish_Environment::Fn as Publish_Environment;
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
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;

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

	let StoreBinary = Constructive::Requirement::Binary::Fn("Store", LandRoot, !IsDebug);

	let RestBinary = Constructive::Requirement::Binary::Fn("Rest", LandRoot, !IsDebug);

	let mut Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Pairs.push(("MaintainBinary", MaintainBinary.as_str()));

	Pairs.push(("StoreBinary", StoreBinary.as_str()));

	Pairs.push(("RestBinary", RestBinary.as_str()));

	Pairs.push(("MAINTAIN_CLI_MERGED", "true"));

	println!("\nPreparing Sky pages and embedded frontend...");

	let SkyArgs =
		["run", "prepublishOnly", "--filter=@codeeditorland/sky", "--force"];

	let SkyCode =
		Stream::Fn("pnpm", &SkyArgs, LandRoot, &Pairs).map_err(|Cause| {
			Enum::Command(format!("Failed to build Sky pages: {Cause}"))
		})?;

	if SkyCode != 0 {
		return Err(Enum::Command(format!(
			"Sky pages build failed with exit code: {SkyCode}"
		)));
	}

	crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn(LandRoot).map_err(|Cause| {
		Enum::Refused(format!("frontend preparation: {Cause}"))
	})
}

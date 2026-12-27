//! # Build::Driver::CLI::Environment::Featureless_Defaults: Apply the default build environment for a profile without a feature set

/// Apply the default build environment for a profile without a feature set
/// (a route-only profile or the standalone run). `HasFeatures` is true when
/// the profile declares its own feature map, in which case its environment is
/// authoritative and no default is supplied. `NODE_VERSION` is deliberately
/// not defaulted here: the build resolves it from the SideCar runtimes
/// provisioned for this host so the newest installed major wins.
pub(crate) fn Fn(
	Profile:&str,

	HasFeatures:bool,

	Environment:&mut HashMap<String, String>,
) {
	if HasFeatures {
		return;
	}

	let Lower = Profile.to_ascii_lowercase();

	let Production = Lower.starts_with("production")
		|| Lower.starts_with("release")
		|| Environment
			.get("NODE_ENV")
			.map(|Value| Value == "production")
			.unwrap_or(false);

	let Defaults:[(&str, &str); 4] = [
		(
			"NODE_ENV",
			match Production {
				true => "production",

				false => "development",
			},
		),
		("Bundle", "true"),
		("Clean", "true"),
		(
			"Compile",
			match Production {
				true => "true",

				false => "false",
			},
		),
	];

	for (Key, Value) in Defaults {
		Environment.entry(Key.to_string()).or_insert_with(|| Value.to_string());
	}
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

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
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};
use self::Fn as Featureless_Defaults;

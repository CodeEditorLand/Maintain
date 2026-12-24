//! # Build::Driver::CLI::Environment::Featureless_Defaults: Apply the default build environment for a profile without a feature set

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

use self::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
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
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;

/// Apply the default build environment for a profile without a feature set
/// (a route-only profile or the standalone run). `HasFeatures` is true when
/// the profile declares its own feature map, in which case its environment is
/// authoritative and no default is supplied.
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

	let Defaults:[(&str, &str); 5] = [
		(
			"NODE_ENV",
			match Production {
				true => "production",

				false => "development",
			},
		),
		("NODE_VERSION", "22"),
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

//! # Build::Driver::CLI::Compile::Compile_Air: Build the Air sidecar with the profile's Air features

/// Build the Air sidecar binary with the features selected for the active
/// profile (`AirFeatures`).
///
/// Desktop `-reactor` profiles select `ReactorIndexing`, so the Air daemon
/// they spawn carries the single-owner `ReactorIndexer`; base profiles leave
/// Air on its legacy path and compile no sidecar here. Rest-kind profiles
/// never reach this stage because they return from the server branch first.
///
/// The binary lands in the workspace target directory next to Mountain
/// (`Target/<profile>/Air[.exe]`), where `AirStart::LaunchAndConnectAir`
/// resolves it.
pub(crate) fn Fn(
	Root:&std::path::Path,

	Environment:&HashMap<String, String>,

	Release:bool,
) -> Type<()> {
	let Features =
		Environment.get("AirFeatures").map(|Each| Each.as_str()).unwrap_or("");

	let Cargo_Arguments = Arguments(Features, Release);

	if Cargo_Arguments.is_empty() {
		return Ok(());
	}

	println!("\nCompiling Air sidecar ({})...", Normalize_Features(Features));

	let Jobs = Hosted::Execution::Worker::Cargo_Jobs_From(
		Environment.get("CARGO_BUILD_JOBS").map(String::as_str),
	)
	.to_string();

	let mut Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Pairs.push(("CARGO_BUILD_JOBS", Jobs.as_str()));

	let Argument_Refs:Vec<&str> =
		Cargo_Arguments.iter().map(String::as_str).collect();

	let Code = Stream::Measured(
		"Maintain.Cargo",

		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Air.rs",

		"cargo",

		&Argument_Refs,

		Root,

		&Pairs,
	)
	.map_err(|Cause| Enum::Command(format!("Air build: {Cause}")))?;

	if Code != 0 {
		return Err(Enum::Refused(format!(
			"Air build failed with exit code {Code}"
		)));
	}

	Ok(())
}

/// The Cargo argument list for one Air sidecar build; empty when the profile
/// selects no Air features (base and Rest-kind profiles).
fn Arguments(Features:&str, Release:bool) -> Vec<String> {
	let Features = Normalize_Features(Features);

	if Features.is_empty() {
		return Vec::new();
	}

	let mut Arguments:Vec<String> = ["build", "-p", "Air", "--bin", "Air"]
		.into_iter()
		.map(str::to_string)
		.collect();

	if Release {
		Arguments.push(String::from("--release"));
	}

	Arguments.push(String::from("--features"));

	Arguments.push(Features);

	Arguments
}

/// Trim, drop empties and deduplicate a comma-separated feature list.
fn Normalize_Features(Features:&str) -> String {
	let mut Out:Vec<&str> = Vec::new();

	for Feature in
		Features.split(',').map(str::trim).filter(|Each| !Each.is_empty())
	{
		if !Out.contains(&Feature) {
			Out.push(Feature);
		}
	}

	Out.join(",")
}

#[cfg(test)]
mod Tests {
	use super::Arguments;

	#[test]
	fn Base_Profile_Builds_No_Air_Sidecar() {
		assert!(Arguments("", false).is_empty());

		assert!(Arguments(" , ", true).is_empty());
	}

	#[test]
	fn Reactor_Profile_Builds_Air_With_Reactor_Indexing() {
		assert_eq!(
			vec![
				"build".to_string(),
				"-p".to_string(),
				"Air".to_string(),
				"--bin".to_string(),
				"Air".to_string(),
				"--features".to_string(),
				"ReactorIndexing".to_string(),
			],
			Arguments(" ReactorIndexing, ReactorIndexing ", false)
		);

		assert_eq!(
			vec![
				"build".to_string(),
				"-p".to_string(),
				"Air".to_string(),
				"--bin".to_string(),
				"Air".to_string(),
				"--release".to_string(),
				"--features".to_string(),
				"ReactorIndexing".to_string(),
			],
			Arguments("ReactorIndexing", true)
		);
	}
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
use ::Runtime::Command::Stream;

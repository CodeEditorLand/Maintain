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

	Environment:&BBTreeMap<String, String>,

	Release:bool,
) -> ErrorResultType<()> {

	let Features =
		Environment.get("AirFeatures").map(|Each| Each.as_str()).unwrap_or("");

	let Cargo_Arguments = Arguments(Features, Release);

	if Cargo_Arguments.is_empty() {
		return Ok(());
	}

	println!("\nCompiling Air sidecar ({})...", Normalize_Features(Features));

	super::Cargo::Fn(
		Root,

		&Cargo_Arguments,

		Environment,

		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Air.rs",
	)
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

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{
	Result::ErrorResultType,
};

use crate::{
	Build::Driver::CLI::{
		Resolve::{
			Build::Fn as Build,
		},
	},
	Configuration,
};

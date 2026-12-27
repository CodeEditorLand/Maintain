//! # Build::Driver::CLI::Stage::Server: Build the node server product for a browser profile: `Rest server` owns

/// Build the node server product for a browser profile: `Rest server` owns
/// the compile, the placements, the atomic swap and the `Rest/Tree` publish.
///
/// Refuses a junction that stays waiting or stale after the producer ran when
/// the store exists, naming the profile (mechanism: `Result` from
/// `Store::Runtime::Junction::Close::Fn`); without a store the producer runs
/// directly.
/// Invalidates the `Rest/Tree` reuse marker after a server build: `Rest server`
/// overwrites the shared tree in modules mode, while the marker is owned by
/// `Prepare` for the Tauri products, so a later bundled build must not trust
/// the old marker. The marker key is test-aware (`Prepare`), and a server
/// build receives the same normalized test environment from `Build`.
pub(crate) fn Fn(Name:&str, Environment:&HashMap<String, String>) -> Type<()> {
	let Root = std::env::current_dir().map_err(|Cause| {
		Enum::Command(format!("current directory: {Cause}"))
	})?;

	let Release = crate::Build::Resolution::Profile_Descriptor::Is_Release(
		Name,
		Environment,
	);

	// A Rest-kind profile builds the Rest binary instead of Mountain. The
	// profile's CargoFeatures are filtered to the features Rest itself
	// declares, so a Rest-kind `-reactor` variation compiles Rest with
	// `RestReactorBuild` and a base profile compiles it without. Without this
	// step the profile would publish RestReactorBuild while reusing whatever
	// feature set the previous Rest.exe happened to be built with.
	let Features:Vec<String> = Environment
		.get("CargoFeatures")
		.map(|Each| {
			Each.split(',')
				.map(str::trim)
				.filter(|Feature| !Feature.is_empty())
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	let mut Rest_Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::Rest_Features(
			&Root, &Features,
		)
		.map_err(|Cause| {
			Enum::Refused(format!("Rest features for profile {Name}: {Cause}"))
		})?;

	// The Rest test stage is compile-time opt-in (`TestStage`, default off).
	// Only an explicitly enabled test axis (which itself requires this
	// Maintain binary to be built with `TestStage`) adds the feature to the
	// Rest build; a product build never compiles test-stage code into Rest.
	let Test_Enabled =
		crate::Build::Driver::CLI::Environment::Test_Build::Read(
			&crate::Build::Driver::CLI::Environment::Test_Build::Effective(
				Environment,
			),
		)
		.map(|Axis| Axis.Is_Enabled())
		.unwrap_or(false);

	if Test_Enabled && !Rest_Features.iter().any(|Each| Each == "TestStage") {
		Rest_Features.push(String::from("TestStage"));
	}

	Ensure_Rest(&Root, Release, &Rest_Features, Name)?;

	let Program = Constructive::Requirement::Binary::Fn("Rest", &Root, Release);

	let Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	println!("\nExecuting: {} server (profile {})", Program, Name);

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Variant = M!(Environment.get("Product").cloned() |> Default);

	let Need = crate::Build::Driver::CLI::Producer::Tree_Need::Fn(&Variant);

	let Engine = Rest_Producer {
		Directory:Root.join("Element/Rest"),

		Environment:Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect(),

		Program,
	};

	crate::Build::Driver::CLI::Producer::Close_Tree::Fn(
		&Knowledge, &Need, &Engine,
	)
	.map_err(|Cause| {
		Enum::Refused(format!("Rest/Tree for profile {Name}: {Cause}"))
	})?;

	let Marker = crate::Build::Driver::CLI::Producer::Tree_Marker::Fn(&Root);

	if Marker.exists() {
		let _ = std::fs::remove_file(&Marker);
	}

	println!(
		"\n{}\nThe server tree is at Element/Rest/Target/Microsoft/VSCode.",
		"Build completed successfully!".green()
	);

	Ok(())
}

/// Compile the Rest binary with exactly the Rest-declared features the profile
/// selects. Cargo is incremental: a profile that selects the same feature set
/// as the current binary is a no-op, while switching between a base and a
/// `-reactor` Rest-kind profile rebuilds Rest's own crate with the gate on or
/// off.
fn Ensure_Rest(
	Root:&std::path::Path,

	Release:bool,

	Features:&[String],

	Name:&str,
) -> Type<()> {
	let mut Arguments:Vec<String> =
		vec![String::from("build"), String::from("-p"), String::from("Rest")];

	if !Features.is_empty() {
		Arguments.push(String::from("--features"));

		Arguments.push(Features.join(","));
	}

	if Release {
		Arguments.push(String::from("--release"));
	}

	let Borrowed:Vec<&str> = Arguments.iter().map(String::as_str).collect();

	println!(
		"\nEnsuring Rest binary features [{}] for profile {} ({})",
		Features.join(","),
		Name,
		match Release {
			true => "release",

			false => "debug",
		}
	);

	let Code =
		crate::Runtime::Command::Stream::Fn("cargo", &Borrowed, Root, &[])
			.map_err(|Cause| {
				Enum::Command(format!("Rest build for profile {Name}: {Cause}"))
			})?;

	if Code != 0 {
		return Err(Enum::Command(format!(
			"Rest build for profile {Name} exited {Code}"
		)));
	}

	Ok(())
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
use self::Fn as Server;

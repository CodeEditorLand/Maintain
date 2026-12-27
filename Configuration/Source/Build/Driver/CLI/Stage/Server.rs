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

	let Program = Constructive::Requirement::Binary::Fn(
		"Rest",
		&Root,
		Environment
			.get("NODE_ENV")
			.map(|Each| Each == "production")
			.unwrap_or(false),
	);

	let Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	println!("\nExecuting: {} server (profile {})", Program, Name);

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Variant = M!(Environment.get("Product").cloned() |> Default);

	let Need = Store::Runtime::Poll::Need::Struct {
		From:"Rest",

		Kind:"Tree",

		Variant:&Variant,
	};

	let Engine = Rest_Producer {
		Directory:Root.join("Element/Rest"),

		Environment:Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect(),

		Program,
	};

	match !crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge) {
		true => {
			Store::Runtime::Junction::Close::Fn(&Knowledge, &Need, &Engine)
				.map_err(|Cause| {
					Enum::Refused(format!(
						"Rest/Tree for profile {Name}: {Cause}"
					))
				})?;
		},

		// No store yet: there is nothing to verify the tree against, so the
		// producer runs directly.
		false => {
			Store::Runtime::Junction::Producer::Trait::Produce(
				&Engine, Need, &Knowledge,
			)
			.map_err(|Cause| {
				Enum::Refused(format!("Rest/Tree for profile {Name}: {Cause}"))
			})?;
		},
	}

	let Marker = Root.join("Element/Rest/Target/.LandRestProduct");

	if Marker.exists() {
		let _ = std::fs::remove_file(&Marker);
	}

	println!(
		"\n{}\nThe server tree is at Element/Rest/Target/Microsoft/VSCode.",
		"Build completed successfully!".green()
	);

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

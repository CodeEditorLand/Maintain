//! # Build::Driver::CLI::Stage::Prepare: Ensure `Rest/Tree` is current before a build consumes it.

/// Ensure `Rest/Tree` is current before a build consumes it.
///
/// Closes the `Rest/Tree` junction through `Rest_Producer` with the same seam
/// `Server()` uses, or runs the producer directly when no store exists.
///
/// Refuses a producer that runs and leaves the need waiting when the store
/// exists (mechanism: `Result` from `Store::Runtime::Junction::Close::Fn`); without a store
/// the producer runs directly.
pub(crate) fn Fn(Environment:&HashMap<String, String>) -> Type<()> {
	let Root = std::env::current_dir().map_err(|Cause| {
		Enum::Command(format!("current directory: {Cause}"))
	})?;

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Release = Environment
		.get("NODE_ENV")
		.map(|Each| Each == "production")
		.unwrap_or(false);

	let Need = Store::Runtime::Poll::Need::Struct { From:"Rest", Kind:"Tree", Variant:"" };

	// The Rest tree is a function of the Product gate and of Wind's compiled
	// IPC tables (the workbench bundle inlines the channel registry and route
	// tables). Wind compiles first, then the marker keys on both, so a stale
	// Wind/Target can never be baked into Rest/Tree.
	let Product = Environment.get("Product").cloned().unwrap_or_default();

	Compile_Wind(&Root, Environment, Release)?;

	let WindIPCDigest = Wind_IPC_Digest(&Root);

	let RewriteDigest = Rest_Rewrite_Digest(&Root);

	let MarkerValue = format!("{Product}|{WindIPCDigest}|{RewriteDigest}");

	let Marker = Root.join("Element/Rest/Target/.LandRestProduct");

	if Root.join("Element/Rest/Target/Microsoft/VSCode/out/vs").exists()
		&& std::fs::read_to_string(&Marker).ok().as_deref()
			== Some(MarkerValue.as_str())
	{
		println!(
			"\nReusing: Rest/Tree for Product={} wind-ipc={} rewrite={} (marker {})",
			Product,
			WindIPCDigest,
			RewriteDigest,
			Marker.display()
		);

		return Ok(());
	}

	if !crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge) {
		let One = Store::Runtime::Junction::Fn(&Knowledge, &Need).map_err(|Cause| {
			Enum::Refused(format!("poll Rest/Tree: {Cause}"))
		})?;

		if One.State == Store::Runtime::Junction::State::Enum::Closed {
			return Ok(());
		}

		println!("\n{} {}", "Preparing:".bold(), One.Sentence());
	}

	let Engine = Rest_Producer {
		Directory:Root.join("Element/Rest"),

		// The resolved build environment is the producer's input: `Product`
		// (and `LandPreset`, `Clean`, `Disable`, `DisableUIFixes`,
		// `SourceMaps`) must reach `Rest server`, or the tree is built for
		// the default product instead of the profile's.
		Environment:Environment
			.iter()
			.map(|(Key, Value)| (Key.clone(), Value.clone()))
			.collect(),

		Program:Constructive::Requirement::Binary::Fn("Rest", &Root, Release),
	};

	let Outcome = match !crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge) {
		true => {
			Store::Runtime::Junction::Close::Fn(&Knowledge, &Need, &Engine)
				.map(|_| ())
				.map_err(Enum::Refused)
		},

		// No store yet: there is nothing to verify the tree against, so the
		// producer runs directly.
		false => {
			Store::Runtime::Junction::Producer::Trait::Produce(&Engine, Need, &Knowledge)
				.map_err(Enum::Refused)
		},
	};

	if Outcome.is_ok() {
		let _ = std::fs::write(&Marker, &MarkerValue);
	}

	Outcome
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

use self::Fn as Prepare;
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

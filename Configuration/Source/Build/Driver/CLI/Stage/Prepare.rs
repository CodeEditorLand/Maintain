//! # Build::Driver::CLI::Stage::Prepare: Ensure `Rest/Tree` is current before a build consumes it.

/// Ensure `Rest/Tree` is current before a build consumes it.
///
/// Closes the `Rest/Tree` junction through `Rest_Producer` with the same seam
/// `Server()` uses, or runs the producer directly when no store exists.
///
/// Refuses a producer that runs and leaves the need waiting when the store
/// exists (mechanism: `Result` from `Store::Runtime::Junction::Close::Fn`);
/// without a store the producer runs directly.
pub(crate) fn Fn(Environment:&HashMap<String, String>) -> Type<()> {
	let Root = std::env::current_dir().map_err(|Cause| {
		Enum::Command(format!("current directory: {Cause}"))
	})?;

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Release = Environment
		.get("NODE_ENV")
		.map(|Each| Each == "production")
		.unwrap_or(false);

	// The explicit test-build identity is part of the tree's reuse key: a
	// product build must never reuse a test-staged tree and a test build must
	// not silently reuse a product tree.
	let TestIdentity =
		crate::Build::Driver::CLI::Environment::Test_Build::Identity(
			Environment,
		)
		.map_err(Enum::Refused)?;

	if TestIdentity
		!= crate::Build::Driver::CLI::Environment::Test_Build::PRODUCT_IDENTITY
		&& Release
	{
		return Err(Enum::Refused(String::from(
			"LandTestMode: refused for release/production build \
			 (NODE_ENV=production); upstream test staging is only available \
			 for debug/test profiles",
		)));
	}

	let Need = Store::Runtime::Poll::Need::Struct {
		From:"Rest",

		Kind:"Tree",

		Variant:"",
	};

	// The Rest tree is a function of the Product gate and of Wind's compiled
	// IPC tables (the workbench bundle inlines the channel registry and route
	// tables). Wind compiles first, then the marker keys on both, so a stale
	// Wind/Target can never be baked into Rest/Tree.
	let Product = Environment.get("Product").cloned().unwrap_or_default();

	// A bundled and a modules tree compile the same modules differently
	// (`Strip::CSSInline` versus the runtime loader), so the mode is part of
	// the reuse key as well.
	let BundleMode =
		Environment.get("LandBundleMode").cloned().unwrap_or_default();

	Compile_Wind(&Root, Environment, Release)?;

	let WindIPCDigest = Wind_IPC_Digest(&Root);

	let RewriteDigest = Rest_Rewrite_Digest(&Root);

	let MarkerValue = Marker_Value(
		&Product,
		&BundleMode,
		&WindIPCDigest,
		&RewriteDigest,
		&TestIdentity,
	);

	let Marker = Root.join("Element/Rest/Target/.LandRestProduct");

	if Root.join("Element/Rest/Target/Microsoft/VSCode/out/vs").exists()
		&& std::fs::read_to_string(&Marker).ok().as_deref()
			== Some(MarkerValue.as_str())
	{
		println!(
			"\nReusing: Rest/Tree for Product={} mode={} wind-ipc={} rewrite={} test={} (marker {})",
			Product,
			BundleMode,
			WindIPCDigest,
			RewriteDigest,
			TestIdentity,
			Marker.display()
		);

		return Ok(());
	}

	if !crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge) {
		let One = Store::Runtime::Junction::Fn(&Knowledge, &Need).map_err(
			|Cause| Enum::Refused(format!("poll Rest/Tree: {Cause}")),
		)?;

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

	let Outcome =
		match !crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge) {
			true => {
				Store::Runtime::Junction::Close::Fn(&Knowledge, &Need, &Engine)
					.map(|_| ())
					.map_err(Enum::Refused)
			},

			// No store yet: there is nothing to verify the tree against, so the
			// producer runs directly.
			false => {
				Store::Runtime::Junction::Producer::Trait::Produce(
					&Engine, Need, &Knowledge,
				)
				.map_err(Enum::Refused)
			},
		};

	if Outcome.is_ok() {
		let _ = std::fs::write(&Marker, &MarkerValue);
	}

	Outcome
}

/// The `Rest/Tree` reuse key: product, bundle mode, Wind IPC tables, Rewrite
/// program and the explicit test-build identity.
fn Marker_Value(
	Product:&str,

	BundleMode:&str,

	WindIPCDigest:&str,

	RewriteDigest:&str,

	TestIdentity:&str,
) -> String {
	format!(
		"{Product}|{BundleMode}|{WindIPCDigest}|{RewriteDigest}|test={TestIdentity}"
	)
}

#[cfg(test)]
mod Tests {
	use super::Marker_Value;

	#[test]
	fn Marker_Key_Tracks_Test_Identity() {
		let Product =
			Marker_Value("Full", "bundled", "wind", "rewrite", "product");

		let Test =
			Marker_Value("Full", "bundled", "wind", "rewrite", "test-abc");

		assert_ne!(Product, Test);

		assert_ne!(
			Test,
			Marker_Value("Full", "bundled", "wind", "rewrite", "test-def")
		);

		assert!(Product.ends_with("|test=product"));

		assert!(Test.ends_with("|test=test-abc"));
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
use self::Fn as Prepare;

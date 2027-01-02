//! # Build::Resolution::Plan::Tests: unit tests for the canonical build-plan resolver
//!
//! ## Contract
//!
//! - Preserves the former inline `mod Tests` cases and source-text assertions verbatim with explicit leaf imports.
//!
//! ## Limits
//!
//! - Test-only leaf; imports Fn, JSON and Resolve from their leaves.

use std::path::{Path, PathBuf};

use super::Fn::Fn as Fn;
use super::JSON::Fn as JSON;
use super::Resolve::Fn as Resolve;

fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

/// The desktop debug base profile carries FeatureCore, DebugREPL and
/// DevLog, stages under Bundled/Bundled, and requires the REPL probe gate.
#[test]
fn ResolvesDebugBundled() {
	let Plan =
		Fn(&Root(), "debug-bundled", &[]).expect("debug-bundled plan");

	assert_eq!(
		Plan.Features,
		vec![
			"FeatureCore".to_string(),
			"DebugREPL".to_string(),
			"DevLog".to_string(),
		]
	);

	assert!(Plan.Air_Features.is_empty());

	assert!(Plan.Requires_Debug_REPL);

	assert_eq!(Plan.Route, "Bundled");

	assert_eq!(Plan.Variant, "Bundled/Workbench");

	assert_eq!(Plan.Icon, "bundled");

	assert_eq!(Plan.Out_Directory, "Target/debug");

	assert_eq!(Plan.Staging, "Bundled/Bundled/debug-bundled");

	assert_eq!(Plan.Bundle_Mode, "bundled");

	assert_eq!(
		Plan.Commands,
		vec![
			"Maintain Build --Profile debug-bundled -- --no-bundle"
				.to_string()
		]
	);
}

/// The Reactor variation adds ReactorBackend before DebugREPL and selects
/// ReactorIndexing for Air, with the Reactor icon and staging label.
#[test]
fn ResolvesDebugBundledReactor() {
	let Plan = Fn(&Root(), "debug-bundled-reactor", &[])
		.expect("debug-bundled-reactor plan");

	assert_eq!(
		Plan.Features,
		vec![
			"FeatureCore".to_string(),
			"ReactorBackend".to_string(),
			"DebugREPL".to_string(),
			"DevLog".to_string(),
		]
	);

	assert_eq!(Plan.Air_Features, vec!["ReactorIndexing".to_string()]);

	assert!(Plan.Requires_Debug_REPL);

	assert_eq!(Plan.Icon, "reactor");

	assert_eq!(Plan.Staging, "Bundled/Reactor/debug-bundled-reactor");

	assert_eq!(Plan.Base, "debug-bundled");

	assert!(Plan.Reactor);
}

/// Rest-kind Browser and Node profiles build the Rest tree, carry no
/// Mountain-only DebugREPL gate, and stage under their own preset.
#[test]
fn ResolvesRestKindProfiles() {
	let Browser =
		Fn(&Root(), "debug-browser-bundled", &[]).expect("browser plan");

	assert_eq!(
		Browser.Features,
		vec!["FeatureCore".to_string(), "DevLog".to_string()]
	);

	assert!(!Browser.Requires_Debug_REPL);

	assert_eq!(
		Browser.Out_Directory,
		"Element/Rest/Target/Microsoft/VSCode"
	);

	assert_eq!(
		Browser.Staging,
		"WorkerBrowser/Bundled/debug-browser-bundled"
	);

	assert_eq!(
		Browser.Commands,
		vec!["Maintain Build --Profile debug-browser-bundled".to_string()]
	);

	let Server =
		Fn(&Root(), "debug-server-node", &[]).expect("server plan");

	assert_eq!(Server.Shell, "Node");

	assert_eq!(
		Server.Out_Directory,
		"Element/Rest/Target/Microsoft/VSCode"
	);

	let Web = Fn(&Root(), "web-browser", &[]).expect("web-browser plan");

	assert_eq!(Web.Features, vec!["FeatureCore".to_string()]);

	assert!(!Web.Requires_Debug_REPL);

	assert_eq!(Web.Bundle_Mode, "modules");

	assert_eq!(Web.Staging, "ServerBrowser/Default/web-browser");

	assert!(Web.Release);
}

/// A manual override that contradicts the plan is refused; a matching one
/// and a non-critical key are accepted.
#[test]
fn RefusesConflictingManualOverride() {
	let Root = Root();

	assert!(
		Fn(
			&Root,
			"debug-bundled-reactor",
			&[(
				String::from("CargoFeatures"),
				String::from("FeatureCore,DevLog"),
			)],
		)
		.is_err(),
		"missing DebugREPL must be refused"
	);

	assert!(
		Fn(
			&Root,
			"debug-bundled-reactor",
			&[(
				String::from("CargoFeatures"),
				String::from("FeatureCore,ReactorBackend,DebugREPL,DevLog"),
			)],
		)
		.is_ok(),
		"matching override is accepted"
	);

	assert!(
		Fn(
			&Root,
			"debug-bundled",
			&[(String::from(crate::Configuration::Profile::CLI::Merge::Flags::Compiler_Key), String::from(crate::Configuration::Profile::CLI::Merge::Flags::Compiler_Default))],
		)
		.is_ok(),
		"non-critical override is ignored"
	);
}

/// The JSON document carries the requested camelCase keys.
#[test]
fn RendersCamelCaseJSON() {
	let Plan =
		Fn(&Root(), "debug-bundled", &[]).expect("debug-bundled plan");

	let Text = JSON(&Plan).expect("serialize");

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("valid JSON");

	for Key in [
		"profile",
		"base",
		"features",
		"airFeatures",
		"route",
		"variant",
		"flavor",
		"icon",
		"outDir",
		"staging",
		"requiresDebugRepl",
		"bundleMode",
		"commands",
		"toolchain",
	] {
		assert!(Value.get(Key).is_some(), "missing JSON key {Key}");
	}

	assert_eq!(Value["profile"], "debug-bundled");

	assert_eq!(Value["requiresDebugRepl"], true);

	assert_eq!(Value["features"][0], "FeatureCore");
}

/// Generated `-reactor` variations and configured aliases resolve through
/// the same canonical plan instead of the declared-profile table.
#[test]
fn ResolvesGeneratedVariationsAndAliases() {
	let Root = Root();

	let Variation =
		Fn(&Root, "debug-reactor", &[]).expect("debug-reactor plan");

	assert_eq!(Variation.Profile, "debug-reactor");

	assert_eq!(Variation.Base, "debug");

	assert!(Variation.Reactor);

	assert_eq!(
		Variation.Features,
		vec![
			"FeatureCore".to_string(),
			"ReactorBackend".to_string(),
			"DebugREPL".to_string(),
			"DevLog".to_string(),
		]
	);

	assert_eq!(Variation.Air_Features, vec!["ReactorIndexing".to_string()]);

	assert_eq!(Variation.Icon, "reactor");

	assert_eq!(Variation.Staging, "Sidecar/Reactor/debug-reactor");

	assert_eq!(Variation.Route, "Sidecar");

	let Alias = Fn(&Root, "dm", &[]).expect("dm alias plan");

	assert_eq!(Alias.Profile, "debug-mountain");

	assert_eq!(Alias.Base, "debug-mountain");

	assert_eq!(Alias.Icon, "rustonly");
}

/// The resolved context carries the profile entry, Route row, Decision row
/// and canonical environment the build driver publishes without resolving
/// them again.
#[test]
fn ResolveReturnsContextForGeneratedVariation() {
	let Root = Root();

	let Configuration =
		crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
			.expect("workspace configuration");

	let Context =
		Resolve(&Root, "debug-bundled-reactor", &[], &[], &Configuration)
			.expect("debug-bundled-reactor context");

	assert_eq!(Context.Plan.Profile, "debug-bundled-reactor");

	assert_eq!(
		Context.Entry.Workbench.as_deref(),
		Some("Bundled/Workbench")
	);

	assert!(Context.Route.is_some());

	assert_eq!(Context.Decision.BuildID, Context.Plan.Build_ID);

	assert_eq!(
		Context.Environment.get("CargoFeatures").map(String::as_str),
		Some("FeatureCore,ReactorBackend,DebugREPL,DevLog")
	);

	assert_eq!(
		Context.Environment.get("IconVariant").map(String::as_str),
		Some("reactor")
	);

	assert_eq!(
		Context.Environment.get("AirFeatures").map(String::as_str),
		Some("ReactorIndexing")
	);

	assert_eq!(
		Context.Environment.get("LandBundleMode").map(String::as_str),
		Some("bundled")
	);

	assert!(!Context.Server_Shell);
}

/// A configured profile without a generated descriptor resolves through
/// the same plan shape from the configured entry and shared composer.
#[test]
fn ResolvesCustomConfiguredProfile() {
	let Root = Root();

	let mut Configuration =
		crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
			.expect("workspace configuration");

	Configuration.Profiles.insert(
		String::from("custom-plan-profile"),
		crate::Configuration::Profile::ConfigurationProfileRow {
			Description: Some(String::from("custom profile")),

			Workbench: Some(String::from("Mountain")),

			Environment: Some(BBTreeMap::new()),

			Features: None,
		},
	);

	let Context =
		Resolve(&Root, "custom-plan-profile", &[], &[], &Configuration)
			.expect("custom profile plan");

	assert_eq!(Context.Plan.Profile, "custom-plan-profile");

	assert_eq!(Context.Plan.Base, "custom-plan-profile");

	assert!(!Context.Plan.Reactor);

	assert_eq!(Context.Plan.Features, vec!["FeatureCore".to_string()]);

	assert_eq!(Context.Plan.Out_Directory, "Target/debug");

	assert_eq!(Context.Plan.Shell, "Tauri");

	assert_eq!(Context.Plan.Route, "custom-plan-profile");

	assert_eq!(
		Context.Plan.Staging,
		"custom-plan-profile/Default/custom-plan-profile"
	);
}

/// An unknown profile is refused with the build CLI's available-profile
/// message.
#[test]
fn RefusesUnknownProfileWithBuildMessage() {
	let Error = Fn(&Root(), "no-such-profile", &[])
		.expect_err("unknown profile must be refused");

	let Text = Error.to_string();

	assert!(
		Text.contains("Profile 'no-such-profile' not found."),
		"{Text}"
	);
}

/// The build driver, ShowProfile, Resolve and Plan delegate to the one
/// resolver instead of resolving aliases, routes, features or Decision rows
/// separately; Run and ValidateProfile do too.
#[test]
fn CLIDelegatesToPlan() {
	let Source = Root().join(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Resolve",
	);

	let Build = std::fs::read_to_string(Source.join("Build.rs"))
		.expect("read Build.rs");

	assert!(Build.contains("Build::Resolution::Plan::Resolve"));

	for Duplicate in [
		"Profile_Descriptor::Apply",
		"Cargo_Features::Fn(",
		"Cargo_Features::Air_Features",
		"Decision::Resolve::Fn",
		"For_Profile::Fn",
		"Route::Output::Environment_Pairs::Fn",
	] {
		assert!(
			!Build.contains(Duplicate),
			"Build.rs must not resolve {Duplicate} separately"
		);
	}

	let Show = std::fs::read_to_string(Source.join("Route_Show.rs"))
		.expect("read Route_Show.rs");

	assert!(Show.contains("Build::Resolution::Plan::Resolve"));

	assert!(!Show.contains("Inspect::Show::Fn"));

	let Dispatch = std::fs::read_to_string(Source.join("Dispatch.rs"))
		.expect("read Dispatch.rs");

	assert!(Dispatch.contains("Command.Selection()"));

	assert!(Dispatch.contains("Inspect::Dispatch::Fn"));

	assert!(Dispatch.contains("Mode::Build"));

	assert!(!Dispatch.contains("Plan::Resolve"));

	assert!(!Dispatch.contains("Inspect::Show::Fn"));

	assert!(!Dispatch.contains("Inspect::Resolve::With_Format"));

	assert!(!Dispatch.contains("Inspect::Validate::From_Plan"));

	assert!(!Dispatch.contains("Inspect::Validate::Fn"));

	let Shared_Dispatch = std::fs::read_to_string(
		Root().join(
			"Element/Maintain/Configuration/Source/Configuration/Profile/CLI/Inspect/Dispatch.rs",
		),
	)
	.expect("read shared Inspect Dispatch.rs");

	assert!(Shared_Dispatch.contains("Route_Show::Fn"));

	assert!(Shared_Dispatch.contains("Route_Show::Resolve"));

	assert!(Shared_Dispatch.contains("Plan::Resolve"));

	assert!(Shared_Dispatch.contains("Inspect::Show::From_Plan"));

	assert!(Shared_Dispatch.contains("Inspect::Validate::From_Plan"));

	assert!(
		Shared_Dispatch.contains("Inspect::Resolve::With_Format_From_Plan")
	);

	assert!(!Shared_Dispatch.contains("Inspect::Show::Fn"));

	assert!(!Shared_Dispatch.contains("Inspect::Validate::Fn"));

	let Run =
		Root().join("Element/Maintain/Configuration/Source/Run/Setup/CLI");

	let Launch = std::fs::read_to_string(Run.join("Launch/Run.rs"))
		.expect("read Launch/Run.rs");

	assert!(Launch.contains("Build::Resolution::Plan::Resolve"));

	assert!(Launch.contains("Prepare::Publish"));

	for Duplicate in [
		"Merge::Alias::Fn",
		"Profile_Descriptor::Apply",
		"Decision::Resolve::Fn",
		"For_Profile::Fn",
		"Route::Output::Environment_Pairs::Fn",
		"Cargo_Features::Fn(",
	] {
		assert!(
			!Launch.contains(Duplicate),
			"Launch/Run.rs must not resolve {Duplicate} separately"
		);
	}

	let Run_Dispatch =
		std::fs::read_to_string(Run.join("Resolve/Dispatch.rs"))
			.expect("read Run Resolve/Dispatch.rs");

	assert!(Run_Dispatch.contains("Command.Selection()"));

	assert!(Run_Dispatch.contains("Inspect::Dispatch::Fn"));

	assert!(Run_Dispatch.contains("Mode::Run"));

	assert!(!Run_Dispatch.contains("Build::Resolution::Plan::Resolve"));

	assert!(!Run_Dispatch.contains("Inspect::Show::From_Plan"));

	assert!(!Run_Dispatch.contains("Inspect::Validate::From_Plan"));

	assert!(
		!Run_Dispatch.contains("Inspect::Resolve::With_Format_From_Plan")
	);

	assert!(!Run_Dispatch.contains("Inspect::Show::Fn"));

	assert!(!Run_Dispatch.contains("Inspect::Validate::Fn"));

	assert!(!Run_Dispatch.contains("Inspect::Resolve::With_Format("));


	for Leaf in [
		"Configuration/Profile/CLI/Inspect/Show.rs",
		"Configuration/Profile/CLI/Inspect/Validate.rs",
		"Configuration/Profile/CLI/Inspect/Resolve/Model.rs",
	] {
		let Source = std::fs::read_to_string(
			Root().join("Element/Maintain/Configuration/Source").join(Leaf),
		)
		.unwrap_or_else(|_| panic!("read {Leaf}"));

		assert!(
			!Source.contains("Merge::Alias::Fn"),
			"{Leaf} must not resolve a profile alias separately"
		);

		assert!(
			!Source.contains("Config.Profiles.get"),
			"{Leaf} must not resolve a profile entry separately"
		);
	}
}

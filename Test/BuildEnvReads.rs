//! # LibraryMaintain::Test::BuildEnvReads: the build/profile env read ratchet
//!
//! Static tests for the compile-time env baking slice: the ratcheting gate
//! (`Gate::Check::Surface::Build_Env_Read_Check`) accepts the current tree, the
//! Mountain consumers resolve product/tier decisions through the generated
//! resolved-environment snapshot (`LandFixTier::Resolve`), and the Mountain
//! build script watches the resolved profile keys it bakes. Not executed while
//! builds are paused; run with
//! `cargo test -p Maintain --test BuildEnvReads`.

use std::path::{Path, PathBuf};

use LibraryMaintain::Gate::Check::Surface::Build_Env_Read_Check;

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

fn mountain_source(Relative:&str) -> String {

	let At =
		root().join("Element/Mountain/Configuration/Source").join(Relative);

	std::fs::read_to_string(&At)
		.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()))
}

#[test]
fn gate_check_is_clean_on_the_live_tree() {

	let Findings = Build_Env_Read_Check::Check(&root());

	assert!(
		Findings.is_empty(),

		"build/profile env read ratchet findings:\n{}",

		Findings.join("\n")
	);
}

#[test]
fn gate_entry_point_passes() {

	assert!(Build_Env_Read_Check::Fn().is_ok());
}

#[test]
fn mountain_profile_and_tier_reads_use_the_generated_environment() {

	for (Relative, Raw) in [
		(
			"IPC/WindServiceHandlers/Shared/Product/ProductRouter/Frozen_Identity.rs",

			"std::env::var(\"ProductFlavor\")",
		),

		(
			"ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs",

			"env::var(\"ProductFlavor\")",
		),

		("Binary/Main/Entry/Setup.rs", "env::var(\"TierWebSocket\")"),

		(
			"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",

			"env::var(\"TierWebSocket\")",
		),

		(
			"Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",

			"env::var(\"TierCommandEventBroadcast\")",
		),

		(
			"IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",

			"env::var(\"TierIPC\")",
		),
	] {
		let Text = mountain_source(Relative);

		assert!(
			!Text.contains(Raw),

			"{Relative} still reads the raw process env: {Raw}"
		);

		assert!(
			Text.contains("LandFixTier::Resolve("),

			"{Relative} must resolve through LandFixTier::Resolve"
		);
	}
}

#[test]
fn cocoon_ws_config_requires_the_compiled_mist_websocket_feature() {

	let Text = mountain_source(
		"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",
	);

	assert!(
		Text.contains("cfg!(feature = \"MistWebSocket\")"),

		"Cocoon WebSocket config must only activate when MistWebSocket is compiled"
	);
}

#[test]
fn build_script_watches_the_resolved_profile_keys() {

	let At = root().join("Element/Mountain/Configuration/Build.rs");

	let Text = std::fs::read_to_string(&At)
		.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()));

	for Key in [
		"ProductFlavor",

		"TierIPC",

		"TierWebSocket",

		"TierCommandEventBroadcast",

		"MistDNS",
	] {
		assert!(
			Text.contains(&format!("\"{Key}\"")),

			"Build.rs must watch the resolved profile key {Key}"
		);
	}

	assert!(
		Text.contains("cargo:rerun-if-env-changed={Key}"),

		"Build.rs must emit rerun-if-env-changed for the resolved profile keys"
	);
}

#[test]
fn generated_environment_table_carries_the_resolved_profile_keys() {

	let At = root()
		.join("Element/Mountain/Configuration/Generated/Rest/Environment.rs");

	let Text = std::fs::read_to_string(&At)
		.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()));

	for Key in [
		"ProductFlavor",

		"TierIPC",

		"TierWebSocket",

		"TierCommandEventBroadcast",

		"MistDNS",
	] {
		assert!(
			Text.contains(&format!("(\"{Key}\",")),

			"the generated Environment table must carry {Key}"
		);
	}
}

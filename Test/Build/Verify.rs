//! # Maintain::Test::Build::Verify: the verification manifest is derived from the build's facts
//!
//! ## Contract
//!
//! - `WritesManifestFromRouteProductHostAndDiscard`: `Build::Verify::Fn` for
//!   `debug-mountain` writes `Target/Verify/Manifest.json` whose `Profile`,
//!   `Preset`, `Variant`, `RouteBanner`, `DocumentMarker`, `Sidecars`,
//!   `Resources` and `Ipc.AllowNoop` match the owning registries (Route row,
//!   product identity, Sidecar preset row, Host resolution, discard
//!   vocabulary), and carries `Producer` and `Digest`.
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Writes the real `Target/Verify/Manifest.json` (the stored artefact); it
//!   does not run a full build.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	collections::HashMap,
	path::PathBuf,
};

use Maintain::Build::Route::{Env_Pairs, For_Profile};
use Maintain::Build::Verify;

fn LandRoot() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn WritesManifestFromRouteProductHostAndDiscard() {
	let Root = LandRoot();

	let Row = For_Profile(&Root, "debug-mountain")
		.expect("Route record parses")
		.expect("debug-mountain maps to a row");

	let mut Environment:HashMap<String, String> = HashMap::new();

	for (Key, Value) in Env_Pairs(&Row) {
		Environment.insert(Key.to_string(), Value);
	}

	let Previous = std::env::current_dir().ok();

	std::env::set_current_dir(&Root).expect("Land root is a directory");

	let Written = Verify::Fn(&Root, "debug-mountain", &Row, &Environment);

	if let Some(Path) = Previous {
		let _ = std::env::set_current_dir(Path);
	}

	Written.expect("the verification manifest is written");

	let Text = std::fs::read_to_string(Root.join("Target/Verify/Manifest.json"))
		.expect("Target/Verify/Manifest.json exists");

	let Data:serde_json::Value =
		serde_json::from_str(&Text).expect("the manifest is JSON");

	assert_eq!(Data["Profile"], "debug-mountain");

	assert_eq!(Data["Preset"], Row.Preset.as_str());

	assert_eq!(Data["Variant"], Row.Variant.as_str());

	assert_eq!(
		Data["RouteBanner"],
		format!("Route={}", Row.Preset)
	);

	assert_eq!(Data["DocumentMarker"], "FIDDEE");

	assert_eq!(Data["Sidecars"], "node");

	assert!(
		Data["Resources"]["Min"].as_u64().unwrap_or(0) > 0,
		"the host resolution lists resources"
	);

	assert!(
		Data["Ipc"]["AllowNoop"]
			.as_array()
			.map(|Rows| Rows.len())
			.unwrap_or(0)
			> 0,
		"the discard vocabulary supplies allowNoop reasons"
	);

	assert!(
		Data["Producer"]
			.as_str()
			.map(|Value| Value.contains("Build/Verify.rs"))
			.unwrap_or(false),
		"the manifest names its producer"
	);

	assert_eq!(
		Data["Digest"].as_str().map(|Value| Value.len()),
		Some(64),
		"the manifest carries the 64-hex digest of its body"
	);
}

//! # Test::Build::Verify::Manifest::WritesManifestFromRouteProductHostAndDiscard: WritesManifestFromRouteProductHostAndDiscard

#[test]
fn WritesManifestFromRouteProductHostAndDiscard() {

	let Root = crate::Support::LandRoot::Fn();

	let Row = For_Profile(&Root, "debug-mountain")
		.expect("Route record parses")
		.expect("debug-mountain maps to a row");

	let mut Environment:BBTreeMap<String, String> = BBTreeMap::new();

	for (Key, Value) in Environment_Pairs(&Row) {
		Environment.insert(Key.to_string(), Value);
	}

	let Previous = std::env::current_dir().ok();

	std::env::set_current_dir(&Root).expect("Land root is a directory");

	let Written = Verify::Fn(&Root, "debug-mountain", &Row, &Environment);

	if let Some(Path) = Previous {
		let _ = std::env::set_current_dir(Path);
	}

	Written.expect("the verification manifest is written");

	let Text =
		std::fs::read_to_string(Root.join("Target/Verify/Manifest.json"))
			.expect("Target/Verify/Manifest.json exists");

	let Data:serde_json::Value =
		serde_json::from_str(&Text).expect("the manifest is JSON");

	assert_eq!(Data["Profile"], "debug-mountain");

	assert_eq!(Data["Preset"], Row.Preset.as_str());

	assert_eq!(Data["Variant"], Row.Variant.as_str());

	assert_eq!(Data["RouteBanner"], format!("Route={}", Row.Preset));

	assert_eq!(Data["DocumentMarker"], "FIDDEE");

	assert_eq!(Data["Sidecars"], "node");

	assert!(
		Data["Resources"]["Min"].as_u64().unwrap_or(0) > 0,

		"the host resolution lists resources"
	);

	assert!(
		Data["IPC"]["AllowNoop"].as_array().map(|Rows| Rows.len()).unwrap_or(0)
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

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::{
	Driver::Verify,
	Resolution::Route::{
		Output::Environment_Pairs::Fn as Environment_Pairs,
		Profile::For_Profile::Fn as For_Profile,
	},
};

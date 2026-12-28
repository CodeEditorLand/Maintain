//! # LibraryMaintain::Test::FeatureMatrix: the feature x capability x knowledge domain
//!
//! Static tests for the tier/flag -> Cargo feature derivation, the Mountain
//! manifest scan and the typed `FeatureMatrix::Derive::Domain` (deterministic,
//! internally consistent, artifact-shaped). Not executed during the paused
//! build; run with `cargo test -p Maintain --test FeatureMatrix`.

use std::{collections::BTreeMap, path::PathBuf};

use Hosted::Derivation::Domain as _;
use LibraryMaintain::{
	Codegen::Output::Tier::CargoFeatures,
	FeatureMatrix::{
		Cargo::{Manifest, Read},
		Contract,
		Derive::{Domain, Fn as Derive, Input},
		Facts,
		Matrix::{Digest_Of, JSON},
	},
};

fn root() -> PathBuf {
	std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn features_of(Pairs:&[(&str, &str)]) -> Vec<&'static str> {
	let Map:BTreeMap<String, String> = Pairs
		.iter()
		.map(|(Key, Value)| ((*Key).to_string(), (*Value).to_string()))
		.collect();

	CargoFeatures::Of(|Key| Map.get(Key).map(String::as_str))
}

#[test]
fn cargo_features_of_maps_declared_tiers_and_flags() {
	assert_eq!(
		features_of(&[("TierWebSocket", "Mist")]),
		vec!["MistWebSocket"]
	);

	// A truthy MistDNS spelling enables the DNS feature; the runtime accepts
	// Enabled/enabled/1/true/On/on.
	for Truthy in ["Enabled", "enabled", "1", "true", "On", "on"] {
		assert_eq!(
			features_of(&[("MistDNS", Truthy)]),
			vec!["MistDNS"],
			"MistDNS={Truthy} must select the MistDNS feature"
		);
	}

	// Disabled values and unmapped tier values contribute nothing.
	assert!(
		features_of(&[("TierWebSocket", "Disabled"), ("MistDNS", "Disabled"),])
			.is_empty()
	);

	assert!(features_of(&[("TierWebSocket", "Mountain")]).is_empty());

	assert!(features_of(&[("MistDNS", "false")]).is_empty());

	// Both flags together keep Const order, then MistDNS, without duplicates.
	assert_eq!(
		features_of(&[("MistDNS", "Enabled"), ("TierWebSocket", "Mist")]),
		vec!["MistWebSocket", "MistDNS"]
	);
}

#[test]
fn mountain_manifest_declares_reactor_umbrella_and_cfg_refs() {
	let Manifest = Read(&root()).expect("Mountain manifest");

	assert!(Manifest.Features.contains_key("ReactorBackend"));

	assert!(Manifest.Features.contains_key("MistWebSocket"));

	assert!(Manifest.Features.contains_key("MistDNS"));

	assert!(Manifest.Umbrella_Member("ReactorIPC"));

	assert!(Manifest.Umbrella_Member("ReactorBuild"));

	assert!(Manifest.Refs("RouteWindow") > 0);

	assert!(Manifest.Refs("MistWebSocket") > 0);

	assert!(Manifest.Refs("MistDNS") > 0);
}

#[test]
fn matrix_derives_all_profiles_features_capabilities_and_knowledge() {
	let Matrix = Derive(&root()).expect("feature matrix");

	assert!(Matrix.Ok(), "invariants failed: {:?}", Matrix.Invariants);

	assert_eq!(Matrix.Counts.Profiles, 96);

	assert!(
		Matrix.Counts.Features >= 67,
		"Mountain declares FeatureCore plus every existing feature; found {}",
		Matrix.Counts.Features
	);

	assert_eq!(Matrix.Counts.Capabilities, 33);

	assert_eq!(Matrix.Knowledge.Counts.get("services"), Some(&817));

	assert_eq!(Matrix.Knowledge.Counts.get("channels"), Some(&99));

	assert_eq!(Matrix.Knowledge.Counts.get("commands"), Some(&2891));

	assert_eq!(Matrix.Knowledge.Counts.get("extensionpoints"), Some(&57));

	let RouteWindow = Matrix
		.Features
		.iter()
		.find(|Each| Each.Name == "RouteWindow")
		.expect("RouteWindow row");

	// Unified core: every profile composes `FeatureCore`, so every profile
	// compiles all five route capabilities; the generated `RouteFeatures`
	// adapter still selects the branches each flavor activates at runtime.
	assert_eq!(RouteWindow.SelectedCount, 96);

	assert_eq!(RouteWindow.Category, "Route");

	let Core = Matrix
		.Features
		.iter()
		.find(|Each| Each.Name == "FeatureCore")
		.expect("FeatureCore row");

	assert_eq!(Core.Category, "CoreUmbrella");

	assert_eq!(Core.SelectedCount, 96);

	assert_eq!(Core.DefaultMember, true);

	let Umbrella = Matrix
		.Features
		.iter()
		.find(|Each| Each.Name == "ReactorBackend")
		.expect("ReactorBackend row");

	assert_eq!(Umbrella.Category, "ReactorUmbrella");

	assert_eq!(Umbrella.SelectedCount, 48);

	let WebSocket = Matrix
		.Capabilities
		.iter()
		.find(|Each| Each.Name == "WebSocket")
		.expect("WebSocket capability");

	assert_eq!(WebSocket.Default, "Disabled");

	assert_eq!(WebSocket.CargoFeatures, vec!["MistWebSocket".to_string()]);

	assert!(Matrix.Profiles.iter().all(|Each| Each.Tiers.len() == 33));

	assert!(Matrix.Profiles.iter().all(|Each| Each.Shim == "None"));

	let Gap_IDs:Vec<&str> =
		Matrix.Gaps.iter().map(|Each| Each.ID.as_str()).collect();

	assert!(Gap_IDs.contains(&"opt-in-features-unselected"));

	assert!(Gap_IDs.contains(&"overlay-only-tier-feature:MistWebSocket"));
}

#[test]
fn matrix_is_deterministic_and_artifacts_are_stable() {
	let First = Derive(&root()).expect("first derivation");

	let Second = Derive(&root()).expect("second derivation");

	assert_eq!(First, Second);

	assert_eq!(First.Digest.len(), 64);

	assert_eq!(Digest_Of(&First).expect("digest"), First.Digest);

	let Text = JSON(&First).expect("matrix json");

	assert!(Text.ends_with('\n'));

	assert!(Text.contains("\"Version\": \"feature-matrix/1\""));

	let Certificate = LibraryMaintain::FeatureMatrix::Matrix::Certificate_JSON(
		&root(),
		&First,
	)
	.expect("certificate");

	assert!(Certificate.contains("\"Schema\": \"Land.Certificate/1\""));

	assert!(Certificate.contains("\"Ok\": true"));

	assert!(Certificate.contains(&First.Digest));

	let Parsed = Hosted::Certificate::Parse(&Certificate)
		.expect("canonical certificate");

	assert_eq!(Parsed.Domain, "Maintain::FeatureMatrix");

	assert_eq!(Parsed.Generator, "Maintain FeatureMatrix");

	assert_eq!(Parsed.Policy, "CheckedIn");

	assert!(Parsed.Key.Is_Canonical());

	assert_eq!(Parsed.Key, Parsed.Input);

	assert!(!Parsed.Inputs.is_empty());

	assert_eq!(Parsed.Outputs.len(), 1);

	assert_eq!(Parsed.Invariants.len(), First.Invariants.len());

	let Problems = Hosted::Certificate::Verify(&Parsed);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");
}

#[test]
fn domain_adapter_fingerprints_round_trips_and_renders_artifacts() {
	let Input = Input::New(root());

	let Fingerprint =
		<Domain as Hosted::Derivation::Domain>::Fingerprint(&Input)
			.expect("fingerprint");

	let _ = Fingerprint;

	let Matrix = Derive(&root()).expect("matrix");

	let Bytes = <Domain as Hosted::Derivation::Domain>::Encode(&Matrix)
		.expect("encode");

	let Decoded =
		<Domain as Hosted::Derivation::Domain>::Decode(&Bytes).expect("decode");

	assert_eq!(Decoded, Matrix);

	let Artifacts =
		<Domain as Hosted::Derivation::Domain>::Artifacts(&Input, &Matrix);

	assert_eq!(Artifacts.len(), 2);

	let Names:Vec<String> = Artifacts
		.iter()
		.map(|Each| {
			Each.Path
				.file_name()
				.and_then(|Name| Name.to_str())
				.unwrap_or_default()
				.to_string()
		})
		.collect();

	assert!(Names.contains(&"FeatureMatrix.json".to_string()));

	assert!(Names.contains(&"Certificate.json".to_string()));

	assert!(Artifacts.iter().all(|Each| Each.Text.ends_with('\n')));
}

#[test]
fn facts_reader_reports_sides_and_slices() {
	let Knowledge = Facts::Read(&root()).expect("facts");

	assert_eq!(Knowledge.Count("services"), 817);

	let All = Knowledge.Slice("services", &["browser", "node"]);

	assert_eq!(All, 817);

	let Browser = Knowledge.Slice("services", &["browser"]);

	let Node = Knowledge.Slice("services", &["node"]);

	assert!(Browser < All);

	assert!(Node < All);

	assert_eq!(
		Knowledge.ServicesBySide.values().sum::<usize>(),
		Knowledge.Count("services")
	);

	assert!(Contract::FactTables.contains(&"extensionpoints"));
}

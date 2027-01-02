//! # LibraryMaintain::Test::FeatureMatrix: the feature x capability x knowledge domain
//!
//! Static tests for the tier/flag -> Cargo feature derivation, the Mountain
//! manifest scan and the typed `FeatureMatrix::Derive::Domain` (deterministic,
//! internally consistent, artifact-shaped). Not executed during the paused
//! build; run with `cargo test -p Maintain --test FeatureMatrix`.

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

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::Domain as _;
use ::CodegenTier::Output::Tier::CargoFeatures;
use LibraryMaintain::FeatureMatrix::{
	Derive::{Domain, Fn as Derive, Input},
	Matrix::Digest_Of,
};
use ::FeatureMatrix::{
	Cargo::{Manifest, Read},
	Contract,
	Facts,
};

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

fn features_of(Pairs: &[(&str, &str)]) -> Vec<&'static str> {
	let Map: BBTreeMap<String, String> = Pairs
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

	assert!(Manifest.Umbrella_Member("ReactorTerminal"));

	assert!(Manifest.Umbrella_Member("ReactorBuild"));

	assert!(Manifest.Refs("RouteWindow") > 0);

	assert!(Manifest.Refs("MistWebSocket") > 0);

	assert!(Manifest.Refs("MistDNS") > 0);
}

#[test]
fn matrix_derives_all_profiles_features_capabilities_and_knowledge() {
	let Matrix = Derive(&root()).expect("feature matrix");

	assert!(Matrix.Ok(), "invariants failed: {:?}", Matrix.Invariants);

	assert_eq!(
		Matrix.Counts.Profiles,
		LibraryMaintain::Build::Resolution::Profile_Descriptor::All().len()
	);

	assert!(
		Matrix.Counts.Features >= 67,
		"Mountain declares FeatureCore plus every existing feature; found {}",
		Matrix.Counts.Features
	);

	assert_eq!(
		Matrix.Counts.Capabilities,
		::FeatureCore::Registry::Capability::Capabilities::Fn().len()
	);

	let Knowledge = Facts::Read(&root()).expect("facts");

	for Table in ["services", "channels", "commands", "extensionpoints"] {
		assert_eq!(
			Matrix.Knowledge.Counts.get(Table),
			Some(&Knowledge.Count(Table)),
			"{Table} count matches the facts reader"
		);
	}

	let RouteWindow = Matrix
		.Features
		.iter()
		.find(|Each| Each.Name == "RouteWindow")
		.expect("RouteWindow row");

	// Unified core: every profile composes `FeatureCore`, so every profile
	// compiles all five route capabilities; the generated `RouteFeatures`
	// adapter still selects the branches each flavor activates at runtime.
	assert_eq!(RouteWindow.SelectedCount, Matrix.Counts.Profiles);

	assert_eq!(RouteWindow.Category, "Route");

	let Core = Matrix
		.Features
		.iter()
		.find(|Each| Each.Name == "FeatureCore")
		.expect("FeatureCore row");

	assert_eq!(Core.Category, "CoreUmbrella");

	assert_eq!(Core.SelectedCount, Matrix.Counts.Profiles);

	assert_eq!(Core.DefaultMember, true);

	let Umbrella = Matrix
		.Features
		.iter()
		.find(|Each| Each.Name == "ReactorBackend")
		.expect("ReactorBackend row");

	assert_eq!(Umbrella.Category, "ReactorUmbrella");

	let Reactor_Profiles = LibraryMaintain::Build::Resolution::Profile_Descriptor::All()
		.iter()
		.filter(|Each| Each.Reactor)
		.count();

	assert_eq!(Umbrella.SelectedCount, Reactor_Profiles);

	let Core = LibraryMaintain::FeatureCore::Derive::Fn(&root())
		.expect("canonical feature core");

	assert_eq!(
		::FeatureCore::Registry::Capability::Find::Fn("WebSocket")
			.expect("WebSocket capability")
			.Default,
		"Disabled"
	);

	assert_eq!(
		::FeatureCore::Registry::Tier::Feature_Rows::Fn()
			.iter()
			.filter(|Each| Each.Key == "TierWebSocket")
			.map(|Each| Each.Feature)
			.collect::<Vec<_>>(),
		vec!["MistWebSocket"]
	);

	assert!(Core.Profiles.iter().all(|Each| {
		Each.Capabilities.len()
			== ::FeatureCore::Registry::Capability::Capabilities::Fn().len()
	}));

	let Gap_IDs: Vec<&str> =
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

	let Certificate = LibraryMaintain::FeatureMatrix::Matrix::Certificate_JSON(
		&root(),
		&First,
	)
	.expect("certificate");

	let Parsed = Hosted::Certificate::Parse(&Certificate)
		.expect("canonical certificate");

	assert_eq!(Parsed.Schema, Hosted::Certificate::Schema);

	assert_eq!(
		Parsed.Metadata.get("Ok").and_then(serde_json::Value::as_bool),
		Some(true)
	);

	assert_eq!(
		Parsed.Metadata.get("Digest").and_then(serde_json::Value::as_str),
		Some(First.Digest.as_str())
	);

	assert!(
		Parsed.Invariants.iter().all(|Each| Each.Ok),
		"every recorded invariant holds"
	);

	assert_eq!(Parsed.Domain, "Maintain::FeatureMatrix");

	assert_eq!(Parsed.Generator, "Maintain FeatureMatrix");

	assert_eq!(Parsed.Policy, "CheckedIn");

	assert!(Parsed.Key.Is_Canonical());

	assert_eq!(Parsed.Key, Parsed.Input);

	assert!(!Parsed.Inputs.is_empty());

	assert!(Parsed.Outputs.is_empty());

	assert_eq!(Parsed.Invariants.len(), First.Invariants.len());

	let Problems = Hosted::Certificate::Verify(&Parsed);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");
}

#[test]
fn domain_adapter_fingerprints_round_trips_and_renders_artifacts() {
	let Input = Input::New(root());

	let _ = <Domain as Hosted::Derivation::Domain>::Fingerprint(&Input)
		.expect("fingerprint");

	let Matrix = Derive(&root()).expect("matrix");

	let Bytes = <Domain as Hosted::Derivation::Domain>::Encode(&Matrix)
		.expect("encode");

	assert_eq!(
		<Domain as Hosted::Derivation::Domain>::Decode(&Bytes).expect("decode"),
		Matrix
	);

	let Artifacts =
		<Domain as Hosted::Derivation::Domain>::Artifacts(&Input, &Matrix);

	assert_eq!(Artifacts.len(), 1);

	let Names: Vec<String> = Artifacts
		.iter()
		.map(|Each| {
			Each.Path
				.file_name()
				.and_then(|Name| Name.to_str())
				.unwrap_or_default()
				.to_string()
		})
		.collect();

	assert!(Names.contains(&"Certificate.json".to_string()));

	assert!(Artifacts.iter().all(|Each| Each.Text.ends_with('\n')));
}

#[test]
fn facts_reader_reports_sides_and_slices() {
	let Knowledge = Facts::Read(&root()).expect("facts");

	let Services = Knowledge.Count("services");

	assert!(Services > 0, "the facts reader reports services");

	let All = Knowledge.Slice("services", &["browser", "node"]);

	assert_eq!(All, Services);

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

#[test]
fn feature_matrix_validate_rejects_tampered_capability_and_missing_feature() {
	use LibraryMaintain::FeatureMatrix::Validate;

	let mut Core = LibraryMaintain::FeatureCore::Derive::Fn(&root())
		.expect("canonical feature core");

	let mut Manifest =
		::FeatureMatrix::Cargo::Read(&root()).expect("Mountain manifest");

	let Knowledge =
		::FeatureMatrix::Facts::Read(&root()).expect("typed knowledge facts");

	let First = Core.Profiles.first().expect("profile snapshot");

	let Capability_Key =
		First.Capabilities.keys().next().cloned().expect("capability key");

	let Selected_Feature = First
		.ProfileFeatures
		.iter()
		.find(|Each| Each.as_str() != "RestReactorBuild")
		.cloned();

	Core.Profiles[0]
		.Capabilities
		.insert(Capability_Key, "TamperedValue".to_string());

	if let Some(Feature) = &Selected_Feature {
		Manifest.Features.remove(Feature);
	}

	let (Invariants, _) = Validate::Fn(&Core, &[], &Manifest, &Knowledge);

	let Capabilities = Invariants
		.iter()
		.find(|Each| Each.ID == "capabilities-valid")
		.expect("capabilities-valid invariant");

	assert!(!Capabilities.Ok, "{Capabilities:?}");

	assert!(
		Capabilities.Detail.contains("TamperedValue"),
		"{}",
		Capabilities.Detail
	);

	if let Some(Feature) = &Selected_Feature {
		let Features = Invariants
			.iter()
			.find(|Each| Each.ID == "features-declared")
			.expect("features-declared invariant");

		assert!(!Features.Ok, "{Features:?}");

		assert!(
			Features.Detail.contains(Feature.as_str()),
			"{}",
			Features.Detail
		);
	}
}

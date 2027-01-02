//! # LibraryMaintain::Test::KnowledgeDCE: the knowledge-driven DCE machine
//!
//! The Rust replacement for `Script/Test/test/knowledge-dce.test.mjs`: the
//! authored-fact parsers (overlays, pins, shim levels) and the full machine
//! (deterministic, complete, internally consistent, tamper-detecting).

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

use LibraryMaintain::KnowledgeDCE::{
	Decide,
	Graph,
	Ingest,
	JSON,
	Parse,
	Plan,
	Run,
	Validate,
};

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

fn json_text(Value: &serde_json::Value) -> String {
	serde_json::to_string(Value).unwrap_or_default()
}

#[test]
fn overlays_parse_nested_tiers_and_product_flavor() {
	let Text = [
		"const Value: Readonly<Record<string, MappingRow>> = {",
		"\tBundled: { Flavor: [\"Bundled\"], Tiers: { Shim: \"None\" } },",
		"\tNodeFirst: {",
		"\t\tFlavor: [\"NodeFirst\"],",
		"\t\tProductFlavor: \"INTNNNNNNN\",",
		"\t\tTiers: {",
		"\t\t\tIPC: \"Node\",",
		"\t\t\tNativeHost: \"Mountain\",",
		"\t\t},",
		"\t},",
		"\tTelemetry: { Flavor: [\"Telemetry\"] },",
		"};",
	]
	.join("\n");

	let Overlays = Parse::Overlays(&Text);

	assert_eq!(
		Overlays["Bundled"].Tiers.get("Shim").map(String::as_str),
		Some("None")
	);

	assert_eq!(
		Overlays["NodeFirst"].ProductFlavor.as_deref(),
		Some("INTNNNNNNN")
	);

	assert_eq!(
		Overlays["NodeFirst"].Tiers.get("IPC").map(String::as_str),
		Some("Node")
	);

	assert_eq!(
		Overlays["NodeFirst"].Tiers.get("NativeHost").map(String::as_str),
		Some("Mountain")
	);

	assert!(Overlays["Telemetry"].Tiers.is_empty());
}

#[test]
fn pins_and_shim_levels_parse_the_authored_typescript() {
	assert_eq!(
		Parse::Pins(
			"const S: ReadonlySet<string> = new Set([\n\t\"nativeHost\",\n\t\"window\",\n\t\"dialog\",\n\t\"nativeDialog\",\n]);\nexport default (P: string | null): boolean => P !== null && S.has(P);",
		),
		vec![
			"dialog".to_string(),
			"nativeDialog".to_string(),
			"nativeHost".to_string(),
			"window".to_string()
		]
	);

	assert_eq!(
		Parse::ShimLevels(
			"type Type = \"None\" | \"Proxy\" | \"Replace\" | \"Own\" | \"Preempt\";\nexport type { Type as default };",
		),
		vec![
			"None".to_string(),
			"Proxy".to_string(),
			"Replace".to_string(),
			"Own".to_string(),
			"Preempt".to_string()
		]
	);
}

#[test]
fn ingest_reuses_the_rust_tables_and_compiled_descriptors() {
	let Ingested = Ingest::Fn(&root()).expect("ingest");

	let Values = &Ingested.Values;

	// Every FeatureCore registry capability row with Key=Capability=Type and
	// sorted allowed unions.
	assert_eq!(
		Values.TierRows.len(),
		::FeatureCore::Registry::Capability::Capabilities::Fn().len()
	);

	let IPC = &Values.TierRows["IPC"];

	assert_eq!(IPC.Key, "IPC");

	assert_eq!(IPC.Default, "Mountain");

	assert_eq!(
		IPC.Allowed,
		vec![
			"Mountain".to_string(),
			"Node".to_string(),
			"NodeDeferred".to_string()
		]
	);

	// The channel route mirror is the Common IPC route table.
	assert_eq!(
		Values.ChannelRouteTier.get("auth").map(String::as_str),
		Some("Auth")
	);

	assert_eq!(Values.ChannelRouteTier.len(), 19);

	assert_eq!(
		Values.RoutePredicatePrefixes,
		vec!["extensionHostStarter".to_string(), "localPty".to_string()]
	);

	// 98 distinct prefixes from the Common channel registry, with the exact
	// `Wire.slice(0, Wire.indexOf(":"))` projection.
	assert_eq!(Values.ChannelPrefixes.len(), 98);

	assert!(Values.ChannelPrefixes.contains(&"MountainIPCInvok".to_string()));

	assert!(Values.ChannelPrefixes.contains(&"auth".to_string()));

	assert!(Values.ChannelPrefixes.contains(&"file".to_string()));

	assert_eq!(
		Values.MountainOwnedRoutes,
		vec![
			"dialog".to_string(),
			"nativeDialog".to_string(),
			"nativeHost".to_string(),
			"window".to_string()
		]
	);

	assert_eq!(
		Values.ShimLevels,
		vec![
			"None".to_string(),
			"Proxy".to_string(),
			"Replace".to_string(),
			"Own".to_string(),
			"Preempt".to_string()
		]
	);

	// 11 shared define rows from Build::Define::Table.
	assert_eq!(Values.DefineTable.len(), 11);

	assert_eq!(Values.DefineTable[0].Define, "__DEV__");

	// Compiled profile descriptors in name order, with the resolved env.
	assert_eq!(
		Values.ProfileDescriptors.len(),
		LibraryMaintain::Build::Resolution::Profile_Descriptor::All().len()
	);

	assert_eq!(Values.ProfileDescriptors[0].Name, "bundler-preparation");

	assert_eq!(
		Values.ProfileEnvs["production-ipc"]
			.get("NODE_ENV")
			.map(String::as_str),
		Some("production")
	);

	assert_eq!(
		Values.ProfileEnvs["production-ipc"].get("TierIPC").map(String::as_str),
		Some("Mountain")
	);

	assert_eq!(
		Values.Overlays.len(),
		Common::Domain::Route::Overlays::Const.len()
	);

	assert_eq!(Values.ChannelRouteAlias.len(), 7);
}

#[test]
fn machine_is_deterministic_complete_and_internally_consistent() {
	let Root = root();

	let Options = Run::Options { Write: false, Services: false };

	let First = Run::Fn(&Root, &Options).expect("first run");

	let Second = Run::Fn(&Root, &Options).expect("second run");

	let Failed: Vec<&Validate::Invariant> =
		First.Invariants.iter().filter(|Each| !Each.Ok).collect();

	assert!(Failed.is_empty(), "failed invariants: {Failed:?}");

	assert_eq!(First.Invariants.len(), 17);

	assert_eq!(
		First.State["PlanDigest"], Second.State["PlanDigest"],
		"plan digest is deterministic"
	);

	let First_Keys: Vec<&str> =
		First.Stages.iter().map(|Each| Each.Key.as_str()).collect();

	let Second_Keys: Vec<&str> =
		Second.Stages.iter().map(|Each| Each.Key.as_str()).collect();

	assert_eq!(First_Keys, Second_Keys, "stage keys are deterministic");

	assert_eq!(First.Certificate["Version"].as_str(), Some("knowledge-dce/5"));

	let ExpectedDigest = JSON::SHA256(&First.Texts.Plan);

	assert_eq!(
		First.Certificate["Metadata"]["PlanDigest"].as_str(),
		Some(ExpectedDigest.as_str())
	);

	assert_eq!(
		First.Certificate["Schema"].as_str(),
		Some("Land.Certificate/1")
	);

	assert_eq!(
		First.Certificate["Domain"].as_str(),
		Some("Maintain.KnowledgeDCE")
	);

	assert_eq!(
		First.Certificate["Machine"].as_str(),
		Some("land-derivation/1")
	);

	assert_eq!(
		First.Certificate["Metadata"]["OutputSchema"].as_str(),
		Some("knowledge-dce/5")
	);

	let Parsed = Hosted::Certificate::Parse(&First.Texts.Certificate)
		.expect("certificate is canonical JSON");

	assert_eq!(Parsed.Key, Parsed.Input);

	assert!(
		Hosted::Certificate::Verify(&Parsed).is_empty(),
		"canonical certificate verifies: {:?}",
		Hosted::Certificate::Verify(&Parsed)
	);

	let Plan = &First.Plan;

	let Ingested = Ingest::Fn(&root()).expect("ingest");

	let Graph = Graph::Build(&Ingested.Values);

	let Expected_Profiles = LibraryMaintain::Build::Resolution::Profile_Descriptor::All().len();

	let Expected_Variants = Expected_Profiles * Graph.TierChangingOverlays.len();

	assert_eq!(
		Plan["Summary"]["Profiles"].as_u64(),
		Some(Expected_Profiles as u64)
	);

	assert_eq!(
		Plan["Summary"]["Variants"].as_u64(),
		Some(Expected_Variants as u64)
	);

	let Capability_Count = ::FeatureCore::Registry::Capability::Capabilities::Fn().len();

	let Tier_Extras = Plan["Summary"]["TierExtras"]
		.as_array()
		.map(|Each| Each.len())
		.unwrap_or(0);

	assert_eq!(
		Plan["Summary"]["Capabilities"].as_u64(),
		Some(Capability_Count as u64)
	);

	assert_eq!(Plan["Summary"]["SharedDefines"].as_u64(), Some(11));

	// Shared defines + two tier defines per capability, Shim and TierExtras
	// row + the three route maps.
	assert_eq!(
		Plan["Summary"]["DefinesPerProfile"].as_u64(),
		Some((11 + 2 * (Capability_Count + 1 + Tier_Extras) + 3) as u64)
	);

	assert_eq!(Plan["Summary"]["RoutePrefixes"].as_u64(), Some(98));

	assert_eq!(Plan["Summary"]["PinnedPrefixes"].as_u64(), Some(4));

	assert_eq!(
		json_text(&Plan["Summary"]["TierExtras"]),
		"[\"CommandEventBroadcast\"]"
	);

	let Profiles = Plan["Profiles"].as_object().expect("profiles");

	assert_eq!(Profiles.len(), Expected_Profiles);

	for (Name, Profile) in Profiles {
		let Defines = &Profile["Defines"];

		let Dispatch: serde_json::Value = serde_json::from_str(
			Defines["__LAND_ROUTE_DISPATCH__"]
				.as_str()
				.expect("dispatch literal"),
		)
		.expect("dispatch JSON");

		assert_eq!(&Dispatch, &Profile["RouteDispatch"], "{Name}");

		for Prefix in ["dialog", "nativeDialog", "nativeHost", "window"] {
			assert_eq!(
				Profile["RouteDispatch"][Prefix].as_str(),
				Some("Mountain"),
				"{Name}:{Prefix}"
			);
		}

		let Tier_Literal: serde_json::Value = serde_json::from_str(
			Defines["__LandTier_IPC__"].as_str().expect("tier literal"),
		)
		.expect("tier JSON");

		assert_eq!(&Tier_Literal, &Profile["Tiers"]["IPC"], "{Name}");
	}

	let Production = &Plan["Profiles"]["production-ipc"];

	assert_eq!(Production["Defines"]["__DEV__"].as_str(), Some("false"));

	assert_eq!(
		Production["Defines"]["__INCREMENT__"].as_str(),
		Some("\"PRODUCTION-Unversioned\"")
	);

	assert_eq!(json_text(&Production["DynamicDefines"]), "[]");

	let Debug = &Plan["Profiles"]["debug-ipc"];

	assert_eq!(Debug["Defines"]["__DEV__"].as_str(), Some("true"));

	assert!(Debug["Defines"]["__INCREMENT__"].is_null());

	assert_eq!(json_text(&Debug["DynamicDefines"]), "[\"__INCREMENT__\"]");

	// Host / embedded-asset invariants mirror Build::Resolution::Host::Resolve.
	let Assets = &Plan["Summary"]["ProfileAssets"];

	assert_eq!(
		json_text(&Assets["production-embedded"]),
		"{\"EmbeddedAssets\":true,\"SchemeAssets\":\"Embedded\"}"
	);

	assert_eq!(
		json_text(&Assets["debug-embedded"]),
		"{\"EmbeddedAssets\":true,\"SchemeAssets\":\"FileSystem\"}"
	);

	assert_eq!(
		json_text(&Assets["production-server"]),
		"{\"EmbeddedAssets\":false,\"SchemeAssets\":\"Embedded\"}"
	);

	assert_eq!(
		json_text(&Assets["production-ipc"]),
		"{\"EmbeddedAssets\":true,\"SchemeAssets\":\"Embedded\"}"
	);

	// Both Tauri hosts embed the frontend: `bundler-preparation` resolves to
	// host `Tauri` (FileSystem scheme, Bundled preset) and still embeds.
	assert_eq!(
		json_text(&Assets["bundler-preparation"]),
		"{\"EmbeddedAssets\":true,\"SchemeAssets\":\"FileSystem\"}"
	);

	assert_eq!(
		Assets.as_object().map(|Each| Each.len()),
		Some(Expected_Profiles)
	);

	let IPC_View = &Plan["Summary"]["ProfileIPCTiers"]["production-ipc"];

	assert_eq!(
		json_text(&IPC_View["Prefixes"]),
		json_text(&serde_json::Value::Array(
			Production["RouteDispatch"]
				.as_object()
				.expect("dispatch")
				.keys()
				.map(|Each| serde_json::Value::String(Each.clone()))
				.collect()
		))
	);

	let IPC_Tiers = IPC_View["Tiers"]
		.as_array()
		.expect("tiers")
		.iter()
		.filter_map(|Each| Each.as_str())
		.collect::<Vec<&str>>();

	assert!(IPC_Tiers.contains(&"Node"));

	assert!(IPC_Tiers.contains(&"Mountain"));

	let Reachable = IPC_View["ReachableRoutePrefixes"]
		.as_array()
		.expect("reachable")
		.iter()
		.filter_map(|Each| Each.as_str())
		.collect::<Vec<&str>>();

	assert!(Reachable.contains(&"auth"));

	// `file` maps to FileSystem, a storage layer rather than a host tier.
	assert!(!Reachable.contains(&"file"));

	assert_eq!(
		Plan["Summary"]["ProfileIPCTiers"].as_object().map(|Each| Each.len()),
		Some(Expected_Profiles)
	);

	let Node_First = &Plan["Variants"]["production-ipc+NodeFirst"];

	assert_eq!(Node_First["ChangedTiers"]["IPC"].as_str(), Some("Node"));

	assert_eq!(
		Node_First["Defines"]["__LandTier_IPC__"].as_str(),
		Some("\"Node\"")
	);

	assert_eq!(
		Node_First["Defines"]["import.meta.env.TierIPC"].as_str(),
		Some("\"Node\"")
	);

	assert!(!Node_First["RouteDispatch"].is_null());

	assert!(
		Node_First["NodePrefixes"]
			.as_array()
			.map(|Each| Each.len())
			.unwrap_or(0)
			> Production["NodePrefixes"]
				.as_array()
				.map(|Each| Each.len())
				.unwrap_or(0)
	);

	let Node_First_Branches: Vec<&str> = Node_First["DeadBranches"]
		.as_array()
		.expect("branches")
		.iter()
		.filter_map(|Each| Each["ID"].as_str())
		.collect();

	assert!(Node_First_Branches.contains(&"ipc:mountain-first-unreachable"));

	let Shim = &Plan["Variants"]["production-ipc+Shim"];

	assert_eq!(Shim["ChangedTiers"]["Shim"].as_str(), Some("Proxy"));

	assert!(Shim["RouteDispatch"].is_null());

	let Shim_Branches: Vec<&str> = Shim["DeadBranches"]
		.as_array()
		.expect("branches")
		.iter()
		.filter_map(|Each| Each["ID"].as_str())
		.collect();

	assert!(!Shim_Branches.contains(&"shim:disabled"));

	// Variants = every profile x every tier-changing overlay.
	assert_eq!(
		Plan["Variants"].as_object().map(|Each| Each.len()),
		Some(Expected_Variants)
	);

	assert_eq!(
		First.Certificate["Metadata"]["Counts"]["Variants"].as_u64(),
		Some(Expected_Variants as u64)
	);

	assert_eq!(
		First.Certificate["Metadata"]["Counts"]["PruneCandidates"].as_u64(),
		Some(0),
		"services skipped: no prune candidates"
	);
}

#[test]
fn stage_keys_change_when_a_decision_changes() {
	let Root = root();

	let Ingested = Ingest::Fn(&Root).expect("ingest");

	let Graph = Graph::Build(&Ingested.Values);

	let Decisions = Decide::DecideProfiles(&Graph, &Ingested.Values);

	let Plan_Value = Plan::BuildPlan(&Graph, &Decisions, None);

	let Before = JSON::SHA256(&JSON::Canonical(&Decisions.View_JSON()));

	let Again = JSON::SHA256(&JSON::Canonical(&Decisions.View_JSON()));

	assert_eq!(Before, Again, "the decision digest is stable");

	let mut Tampered = Decisions.clone();

	Tampered
		.Profiles
		.get_mut("production-ipc")
		.expect("profile")
		.Tiers
		.insert("Tasks".to_string(), "Mountain".to_string());

	assert_ne!(
		JSON::SHA256(&JSON::Canonical(&Tampered.View_JSON())),
		Before,
		"one changed tier literal changes the decision digest"
	);

	// ValidatePlan reports the tampered tier as a route-projection mismatch
	// (`tasks` dispatches to Node in the untouched define literals).
	let Invariants =
		Validate::Fn(&Graph, &Tampered, &Plan_Value, &Ingested.Values, None);

	assert!(
		!Invariants
			.iter()
			.find(|Each| Each.ID == "route-projection")
			.expect("route-projection invariant")
			.Ok
	);
}

#[test]
fn canonical_and_pretty_json_are_sorted_key_deterministic() {
	let Value = JSON::Object(vec![
		("Zed", serde_json::Value::from(1u64)),
		("Alpha", serde_json::Value::String("x".to_string())),
		(
			"Nested",
			JSON::Object(vec![
				("B", serde_json::Value::Null),
				("A", serde_json::Value::Bool(true)),
			]),
		),
	]);

	assert_eq!(
		JSON::Canonical(&Value),
		"{\"Alpha\":\"x\",\"Nested\":{\"A\":true,\"B\":null},\"Zed\":1}"
	);

	assert_eq!(
		JSON::Pretty(&Value),
		"{\n  \"Alpha\": \"x\",\n  \"Nested\": {\n    \"A\": true,\n    \"B\": null\n  },\n  \"Zed\": 1\n}\n"
	);

	assert_eq!(
		JSON::SHA256("abc"),
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);
}

#[test]
fn knowledge_dce_validator_skips_without_artifacts_and_flags_partial_artifacts()
{
	use ::ValidateModel::{Options, Report};
	use LibraryMaintain::Validate::Check;

	let Fixture =
		TestSupport::Scratch::Dir::Fn("land-knowledge-dce-validator", "tree");

	std::fs::create_dir_all(&Fixture).expect("fixture root");

	let Options = Options::ValidateModelOptionsRow {
		Root: Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Empty = Check::Knowledge_DCE_Parity::Run(&Options);

	assert_eq!(Empty.Counts().Error, 0, "{:?}", Empty.Results);

	assert!(
		Empty.Results.iter().any(|Each| {
			Each.Level == Report::Level::Info
				&& Each.Check == "knowledge-DCE artifacts"
				&& Each.Detail.contains("skipped")
		}),
		"{:?}",
		Empty.Results
	);

	let Directory = Fixture.join(".config/land/generated/knowledge-dce");

	std::fs::create_dir_all(&Directory).expect("knowledge-dce directory");

	std::fs::write(Directory.join("Certificate.json"), "{}\n")
		.expect("certificate fixture");

	let Partial = Check::Knowledge_DCE_Parity::Run(&Options);

	assert!(
		Partial.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "knowledge-DCE artifacts complete"
				&& Each.Detail.contains("must both exist")
		}),
		"{:?}",
		Partial.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

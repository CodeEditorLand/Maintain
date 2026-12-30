//! # FeatureCore::Tests: opt-in unit tests for the unified feature core
//!
//! ## Contract
//!
//! - Pure tests over `Registry` (declarations, umbrella membership, default
//!   strategy, tier mapping) and `Validate::Fn` (with synthetic manifests and
//!   snapshots); no filesystem or repository reads.
//! - Repository-level parity (96 profiles, Cargo manifests, emitted artifacts)
//!   is owned by the `FeatureCoreCheck` gate and `Maintain FeatureCore
//!   --Check`.
//!
//! ## Limits
//!
//! - `#[cfg(test)]` only: a normal build never compiles or runs these tests.

use std::collections::BTreeMap;

use ::FeatureCore::{
	Model::{
		Availability,
		Capability_Def,
		CapabilityRow,
		Core,
		CountsRow,
		Feature_Def,
		FeatureRow,
		FeatureSnapshot,
		Policy,
		Strategy,
	},
	Registry,
};

use super::{Contract, Render, Validate};

fn Manifests() -> BTreeMap<String, Vec<String>> {
	let mut Out:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for (Owner, _) in Registry::Owner_Manifests {
		Out.insert(
			(*Owner).to_string(),
			Registry::Features()
				.iter()
				.filter(|Each| Each.Owner == *Owner)
				.map(|Each| Each.ID.to_string())
				.collect(),
		);
	}

	Out
}

/// A minimal snapshot carrying every registry row and every capability so the
/// pure invariants can be evaluated without the repository.
fn Snapshot(Name:&str, Base:&str, Reactor:bool) -> FeatureSnapshot {
	let Capabilities:BTreeMap<String, String> = Registry::Capabilities()
		.iter()
		.map(|Each| (Each.Name.to_string(), Each.Default.to_string()))
		.collect();

	let mut Features = Vec::new();

	for Row in Registry::Features() {
		let Enabled = Row.Policy == Policy::Default
			&& Row.Owner == "Mountain"
			&& Row.Domain != "Route";

		let Availability = match Enabled {
			true => super::Resolve::Availability_Of(Row),

			false => Availability::Unavailable,
		};

		let Implementation = match Enabled {
			true => super::Resolve::Implementation_Of(Row).to_string(),

			false => String::new(),
		};

		let Reason = match Enabled {
			true => String::from("enabled"),

			false => String::from("test"),
		};

		Features.push(::FeatureCore::Model::SnapshotFeature {
			ID:Row.ID.to_string(),
			Owner:Row.Owner.to_string(),
			Enabled,
			Reachable:true,
			Strategy:Row.Strategy,
			Availability,
			Implementation,
			Reason,
		});
	}

	let Conformance:Vec<::FeatureCore::Model::ConformanceHook> =
		Registry::Features()
			.iter()
			.zip(Features.iter())
			.filter(|(_, Row)| Row.Enabled)
			.map(|(Def, Row)| {
				::FeatureCore::Model::ConformanceHook {
					Feature:Def.ID.to_string(),
					Family:Def.TestHooks.join(","),
					Availability:Row.Availability,
					NonReactor:Def.NonReactor.to_string(),
					Reactor:Def.Reactor.to_string(),
				}
			})
			.collect();

	FeatureSnapshot {
		Schema:String::from("land.feature-snapshot/1"),

		Profile:Name.to_string(),

		Base:Base.to_string(),

		Flavor:String::from("test"),

		Shell:String::from("Tauri"),

		Workbench:String::from("Bundled"),

		ExtensionHost:String::from("CocoonNode"),

		Transport:String::from("TauriIPC"),

		Classification:String::new(),

		Reactor,

		CargoProfile:String::from("dev"),

		CargoFeatures:match Reactor {
			true => vec![String::from("ReactorBackend")],

			false => Vec::new(),
		},

		ProfileFeatures:Vec::new(),

		DerivedFeatures:Vec::new(),

		Capabilities,

		Defines:BTreeMap::new(),

		Features,

		Conformance,
	}
}

#[test]
fn Registry_Declares_Unique_Features_And_Capabilities() {
	let Features = Registry::Features();

	let Capabilities = Registry::Capabilities();

	assert!(Features.len() >= 80, "registry has {} features", Features.len());

	assert_eq!(Capabilities.len(), 33);

	let mut IDs:Vec<(&str, &str)> =
		Features.iter().map(|Each| (Each.Owner, Each.ID)).collect();

	IDs.sort();

	let Before = IDs.len();

	IDs.dedup();

	assert_eq!(Before, IDs.len(), "duplicate (Owner, ID) keys in registry");

	// Cross-owner Cargo names are distinct rows.
	assert!(Registry::Find_Feature_Of("Mountain", "MistDNS").is_some());

	assert!(Registry::Find_Feature_Of("Air", "MistDNS").is_some());

	assert!(Registry::Find_Feature_Of("Rest", "TestStage").is_some());

	assert!(Registry::Find_Feature_Of("Maintain", "TestStage").is_some());

	assert!(Registry::Find_Feature_Of("Air", "TestStage").is_none());

	let mut Names:Vec<&str> =
		Capabilities.iter().map(|Each| Each.Name).collect();

	Names.sort();

	let Before = Names.len();

	Names.dedup();

	assert_eq!(Before, Names.len(), "duplicate capability names");
}

#[test]
fn Registry_Defaults_To_Upstream_TypeScript_Shim() {
	assert_eq!(Strategy::DEFAULT, Strategy::UpstreamTypeScriptShim);

	assert!(
		Registry::Features()
			.iter()
			.filter(|Each| Each.Strategy == Strategy::UpstreamTypeScriptShim)
			.count()
			> 0,
		"no feature uses the default upstream shim strategy"
	);

	// Native Rust is reserved for the host boundary, build/control plane and
	// performance paths: every native row names a reactor/host implementation.
	for Row in Registry::Features() {
		assert!(
			!Row.NonReactor.trim().is_empty() && !Row.Reactor.trim().is_empty(),
			"{}: missing implementation",
			Row.ID
		);
	}
}

#[test]
fn Registry_Umbebrella_Members_Are_Reactor_Rows_And_Not_Overlapping() {
	let Members = Registry::Reactor_Umbrella_Members;

	assert_eq!(Members.len(), 45);

	assert!(Registry::Reactor_Not_Umbrella.is_empty());

	for Promoted in ["ReactorNotificationProgress", "ReactorGitProcess"] {
		assert!(
			Members.contains(&Promoted),
			"{Promoted} must be a ReactorBackend umbrella member"
		);
	}

	for Member in Members {
		let Row = Registry::Find_Feature(Member)
			.unwrap_or_else(|| panic!("missing umbrella member {Member}"));

		assert_eq!(Row.Owner, "Mountain");

		assert!(
			matches!(Row.Policy, Policy::Reactor | Policy::BuildOnly),
			"{Member} must be a Reactor*/BuildOnly row"
		);

		assert!(!Registry::Reactor_Not_Umbrella.contains(Member));
	}

	let Umbrella = Registry::Find_Feature("ReactorBackend").unwrap();

	assert_eq!(Umbrella.Policy, Policy::ReactorUmbrella);

	assert_eq!(Umbrella.Requires, Members);
}

#[test]
fn Tier_Feature_Mapping_Matches_The_Canonical_Rows() {
	let Lookup = |Key:&str| -> Option<&'static str> {
		match Key {
			"TierWebSocket" => Some("Mist"),

			"MistDNS" => Some("1"),

			_ => None,
		}
	};

	assert_eq!(
		Registry::Tier_Feature_Of(Lookup),
		vec!["MistWebSocket", "MistDNS"]
	);

	assert!(Registry::Tier_Feature_Of(|_| None).is_empty());

	assert_eq!(Registry::Tier_Feature_Rows().len(), 1);
}

#[test]
fn Validate_Accepts_A_Registry_Shaped_Snapshot_And_Rejects_Drift() {
	let Features = Registry::Features();

	let Capabilities = Registry::Capabilities();

	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let Manifests = Manifests();

	let (Invariants, Gaps) =
		Validate::Fn(Features, Capabilities, &Profiles, &Manifests);

	let Failing:Vec<&str> = Invariants
		.iter()
		.filter(|Each| !Each.Ok)
		.map(|Each| Each.ID.as_str())
		.collect();

	assert!(Failing.is_empty(), "unexpected failing invariants: {Failing:?}");

	assert!(!Gaps.is_empty(), "gaps should report opt-in/native rows");

	// Removing one manifest feature must be reported by declared-features.
	let mut Broken = Manifests.clone();

	Broken.get_mut("Mountain").unwrap().remove(0);

	let (Invariants, _) =
		Validate::Fn(Features, Capabilities, &Profiles, &Broken);

	assert!(
		!Invariants
			.iter()
			.find(|Each| Each.ID == "declared-features")
			.unwrap()
			.Ok
	);
}

#[test]
fn Feature_Row_Builder_Keeps_Defaults_And_Overrides_Only_Named_Fields() {
	let Row = FeatureRow::New(
		"Example",
		"Mountain",
		"Feature",
		Strategy::UpstreamTypeScriptShim,
		Policy::OptIn,
		"summary",
	)
	.Hosts(&["Tauri"])
	.Requires(&["FeatureCore"]);

	assert_eq!(Row.ID, "Example");

	assert_eq!(Row.Strategy, Strategy::UpstreamTypeScriptShim);

	assert_eq!(Row.Policy, Policy::OptIn);

	assert_eq!(Row.Hosts, &["Tauri"]);

	assert_eq!(Row.Requires, &["FeatureCore"]);

	assert_eq!(Row.TestHooks, &["feature-core-conformance"]);

	let Capability =
		CapabilityRow::New("Example", "Workbench", "A", &["A", "B"], "summary");

	assert_eq!(Capability.Strategy, Strategy::UpstreamTypeScriptShim);

	assert_eq!(Capability.Default, "A");
}

#[test]
fn Grove_Row_Reports_Experimental_Unavailable_Host() {
	let Row = Registry::Find_Feature("grove").expect("grove row registered");

	assert_eq!(Row.Owner, "Mountain");

	assert!(
		Row.Summary.contains("experimental/unavailable"),
		"grove summary must not claim a working Grove WASM host: {}",
		Row.Summary
	);

	assert!(
		Row.NonReactor.contains("no runnable Grove host is launched"),
		"grove non-reactor implementation must state the host is not launched: {}",
		Row.NonReactor
	);

	assert!(
		Row.Reactor.contains("Unavailable"),
		"grove reactor implementation must stay unavailable: {}",
		Row.Reactor
	);
}

#[test]
fn Graph_Projects_Closure_And_Publishes_Typed_Rows() {
	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let Core = Core {
		Schema:String::from("land.feature-core/1"),

		Version:Contract::Version.to_string(),

		Domain:String::from("Maintain.FeatureCore"),

		Classification:String::new(),

		Features:Registry::Features().iter().map(Feature_Def).collect(),

		Capabilities:Registry::Capabilities()
			.iter()
			.map(Capability_Def)
			.collect(),

		Profiles,

		Invariants:Vec::new(),

		Gaps:Vec::new(),

		Counts:CountsRow {
			Profiles:2,

			Features:Registry::Features().len(),

			Capabilities:Registry::Capabilities().len(),

			ReactorProfiles:1,

			EnabledFeatures:0,

			NativeStrategies:0,

			UpstreamShimStrategies:0,
		},

		Digest:"a".repeat(64),
	};

	let Invariant = super::Graph::Invariant(&Core);

	assert!(Invariant.Ok, "graph invariant failed: {}", Invariant.Detail);

	let Rows = super::Graph::Rows(&Core);

	assert!(Rows.iter().all(|Each| {
		Each.Kind == Store::Derived::Kind::Enum::FeatureGraph
			&& Each.Source_Digest == Core.Digest
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Key
			== "Edge/Requires/Feature/Mountain::FeatureCore->Feature/Mountain::RouteWindow"
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Key == "Projection/Mountain.FeatureCore.Manifest"
	}));

	let Store_Path = std::env::temp_dir()
		.join(format!("land-feature-graph-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&Store_Path);

	assert_eq!(
		super::Graph::Publish_To(&Store_Path, &Core).expect("publish graph"),
		Rows.len()
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store_Path,
			Store::Derived::Kind::Enum::FeatureGraph,
		)
		.expect("read graph")
		.len(),
		Rows.len()
	);

	let _ = std::fs::remove_file(&Store_Path);
}

#[test]
fn Validate_Rejects_Unknown_Capabilities_And_Disallowed_Values() {
	let mut Features = Registry::Features().to_vec();

	Features.push(
		FeatureRow::New(
			"UnknownCapabilityRequirement",
			"Mountain",
			"Feature",
			Strategy::UpstreamTypeScriptShim,
			Policy::OptIn,
			"test row naming an unknown capability",
		)
		.Requires(&["Tier.NotACapability"]),
	);

	Features.push(
		FeatureRow::New(
			"UnknownTierRequirement",
			"Mountain",
			"Feature",
			Strategy::UpstreamTypeScriptShim,
			Policy::OptIn,
			"test row naming an unknown tier capability",
		)
		.Tiers(&["NotACapability=On"]),
	);

	Features.push(
		FeatureRow::New(
			"DisallowedTierValue",
			"Mountain",
			"Feature",
			Strategy::UpstreamTypeScriptShim,
			Policy::OptIn,
			"test row naming a disallowed capability value",
		)
		.Tiers(&["WebSocket=NotAValue"]),
	);

	let Capabilities = Registry::Capabilities();

	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let (Invariants, _) =
		Validate::Fn(&Features, Capabilities, &Profiles, &Manifests());

	let Known = Invariants
		.iter()
		.find(|Each| Each.ID == "capabilities-known")
		.expect("capabilities-known invariant");

	assert!(!Known.Ok, "unknown capabilities must be rejected");

	assert!(
		Known.Detail.contains("Tier.NotACapability"),
		"missing unknown `Tier.` requirement detail: {}",
		Known.Detail
	);

	assert!(
		Known.Detail.contains("NotACapability=On"),
		"missing unknown tier requirement detail: {}",
		Known.Detail
	);

	assert!(
		Known.Detail.contains("WebSocket=NotAValue"),
		"missing disallowed value detail: {}",
		Known.Detail
	);

	// An unknown capability in a snapshot is rejected as well.
	let mut Broken = Profiles.clone();

	Broken[0]
		.Capabilities
		.insert(String::from("NotACapability"), String::from("On"));

	let (Invariants, _) =
		Validate::Fn(Registry::Features(), Capabilities, &Broken, &Manifests());

	let Known = Invariants
		.iter()
		.find(|Each| Each.ID == "capabilities-known")
		.expect("capabilities-known invariant");

	assert!(
		!Known.Ok && Known.Detail.contains("NotACapability"),
		"unknown snapshot capability must be rejected: {}",
		Known.Detail
	);
}

#[test]
fn Render_Projects_The_Typed_Runtime_Capability_API() {
	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let Core = Core {
		Schema:String::from("land.feature-core/1"),

		Version:Contract::Version.to_string(),

		Domain:Contract::DomainID.to_string(),

		Classification:String::new(),

		Features:Registry::Features().iter().map(Feature_Def).collect(),

		Capabilities:Registry::Capabilities()
			.iter()
			.map(Capability_Def)
			.collect(),

		Profiles,

		Invariants:Vec::new(),

		Gaps:Vec::new(),

		Counts:CountsRow {
			Profiles:2,

			Features:Registry::Features().len(),

			Capabilities:Registry::Capabilities().len(),

			ReactorProfiles:1,

			EnabledFeatures:0,

			NativeStrategies:0,

			UpstreamShimStrategies:0,
		},

		Digest:"a".repeat(64),
	};

	let Rust = Render::Render_Rust(&Core);

	assert!(Rust.contains("pub mod Runtime {"), "missing Rust Runtime module");

	assert!(
		Rust.contains("pub mod Feature {")
			&& Rust.contains("pub mod Capability {"),
		"missing Rust feature/capability modules"
	);

	assert!(
		Rust.contains("pub mod Profile {")
			&& Rust.contains("pub mod Kind {")
			&& Rust.contains("pub mod Flavor {")
			&& Rust.contains("pub mod Build {"),
		"missing Rust profile/kind/flavor/build modules"
	);

	for Def in Core.Features.iter().filter(|Each| Each.Owner == "Mountain") {
		assert!(
			Rust.contains(&format!("cfg!(feature = \"{}\")", Def.ID)),
			"missing compile-time constant for Mountain feature {}",
			Def.ID
		);
	}

	for Capability in Registry::Capabilities() {
		assert!(
			Rust.contains(&format!("\"{}\"", Capability.Name)),
			"missing Rust capability name {}",
			Capability.Name
		);
	}

	assert!(
		Rust.contains("Runtime::Feature::Compiled(CargoFeature)"),
		"legacy Compiled must delegate to the typed runtime API"
	);

	assert!(
		Rust.contains("pub Enabled:&'static [u8],")
			&& Rust.contains("pub Inactive:&'static [u8],"),
		"profile snapshots must carry compact feature indices"
	);

	assert!(
		!Rust.contains("pub Features:&'static [SnapshotFeature],")
			&& !Rust.contains(
				"pub Defines:&'static [(&'static str, &'static str)],"
			),
		"profile snapshots must not carry full feature rows or duplicated defines"
	);

	assert!(
		Rust.contains(
			"pub fn Features(Profile:&ProfileSnapshot) -> Vec<SnapshotFeature>"
		) && Rust.contains(
			"pub fn Defines(Profile:&ProfileSnapshot) -> Vec<(String, &'static str)>"
		),
		"missing compact profile resolvers"
	);

	assert!(
		Rust.contains("pub const SHIM_NON_REACTOR:&str =")
			&& Rust.contains("Implementation:SHIM_NON_REACTOR"),
		"FeatureDef must carry the shared implementation once"
	);

	assert_eq!(
		Rust.matches("SnapshotFeature {").count(),
		2,
		"profile snapshots must emit indices, not SnapshotFeature rows"
	);

	let TypeScript = Render::Render_Runtime_TS(&Core);

	let Compact = Render::Render_Capability_TS(&Core);

	assert!(
		Compact.contains("export const CapabilityName = {")
			&& Compact.contains("export const CapabilityNames:")
			&& Compact.contains("export const CapabilityDomain:")
			&& Compact.contains("export const CapabilityDefault:")
			&& Compact.contains("export const CapabilityValues:")
			&& Compact.contains("export function IsCapabilityName(")
			&& Compact.contains("export function CapabilityDefaultOf(")
			&& Compact.contains("export function CapabilityValuesOf(")
			&& Compact.contains("export function CapabilityAccepts("),
		"missing compact TypeScript capability constants"
	);

	assert!(
		TypeScript.contains("export * from \"./Capability.js\";")
			&& TypeScript.contains(
				"import { IsCapabilityName } from \"./Capability.js\";"
			)
			&& !TypeScript.contains("export const CapabilityName = {")
			&& !TypeScript.contains("export const CapabilityDefault:")
			&& !TypeScript.contains("export const CapabilityValues:")
			&& !TypeScript.contains("export function IsCapabilityName(")
			&& !TypeScript.contains("export function CapabilityDefaultOf(")
			&& !TypeScript.contains("export function CapabilityValuesOf(")
			&& !TypeScript.contains("export function CapabilityAccepts("),
		"runtime API must re-export the compact capability module without duplicating it"
	);

	assert!(
		TypeScript.contains("export const ProfileKind:")
			&& TypeScript.contains("export const ProfileBuild:")
			&& TypeScript.contains("export const ProfileFlavor:")
			&& TypeScript.contains("export const ProfileCapabilities:")
			&& TypeScript.contains("export function CapabilityValue(")
			&& TypeScript.contains("export function IsFeatureName("),
		"missing TypeScript profile/kind/flavor/build/capability queries"
	);

	for Capability in Registry::Capabilities() {
		assert!(
			Compact.contains(&format!(
				"{}: \"{}\"",
				Capability.Name, Capability.Name
			)),
			"missing TypeScript capability name {}",
			Capability.Name
		);
	}

	assert!(
		Contract::Projections.iter().any(|&(Key, Path, ..)| {
			Key == "Common.FeatureCore.Capability"
				&& Path == Contract::CapabilityTypeScriptModule
		}),
		"compact capability projection must be declared in Contract::Projections"
	);

	assert!(
		Render::Render_TS(&Core).contains(
			"export * from \"@codeeditorland/common/Generated/FeatureCore/Runtime.js\";"
		),
		"Sky defines must re-export the one Common runtime API"
	);
}

#[test]
fn Compact_Profile_Indices_Round_Trip_Through_FeatureDef() {
	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let Core = Core {
		Schema:String::from("land.feature-core/1"),

		Version:Contract::Version.to_string(),

		Domain:Contract::DomainID.to_string(),

		Classification:String::new(),

		Features:Registry::Features().iter().map(Feature_Def).collect(),

		Capabilities:Registry::Capabilities()
			.iter()
			.map(Capability_Def)
			.collect(),

		Profiles,

		Invariants:Vec::new(),

		Gaps:Vec::new(),

		Counts:CountsRow {
			Profiles:2,

			Features:Registry::Features().len(),

			Capabilities:Registry::Capabilities().len(),

			ReactorProfiles:1,

			EnabledFeatures:0,

			NativeStrategies:0,

			UpstreamShimStrategies:0,
		},

		Digest:"a".repeat(64),
	};

	let mut Index_Of:BTreeMap<String, u8> = BTreeMap::new();

	for (Index, Def) in Core.Features.iter().enumerate() {
		Index_Of.insert(format!("{}::{}", Def.Owner, Def.ID), Index as u8);
	}

	for Profile in &Core.Profiles {
		let (Enabled, Inactive) =
			Render::Compact_Profile(&Core, Profile, &Index_Of);

		assert!(!Enabled.is_empty(), "synthetic profile enables no feature");

		let Expected:Vec<&str> = Profile
			.Features
			.iter()
			.filter(|Each| Each.Enabled)
			.map(|Each| Each.ID.as_str())
			.collect();

		let Actual:Vec<&str> = Enabled
			.iter()
			.map(|Index| Core.Features[*Index as usize].ID.as_str())
			.collect();

		assert_eq!(Actual, Expected);

		let Expected_Inactive:Vec<&str> = Profile
			.Features
			.iter()
			.filter(|Each| {
				Each.Enabled && Each.Availability.Key() == "Unavailable"
			})
			.map(|Each| Each.ID.as_str())
			.collect();

		let Actual_Inactive:Vec<&str> = Inactive
			.iter()
			.map(|Index| Core.Features[*Index as usize].ID.as_str())
			.collect();

		assert_eq!(Actual_Inactive, Expected_Inactive);
	}
}

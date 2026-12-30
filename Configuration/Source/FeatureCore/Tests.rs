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

use bbtree::unsync::BBTreeMap;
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
		TierGate,
	},
	Registry,
};

use super::{Contract, Render, Validate};

fn Manifests() -> BBTreeMap<String, Vec<String>> {
	let mut Out:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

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
	let Capabilities:BBTreeMap<String, String> = Registry::Capabilities()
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

		Defines:BBTreeMap::new(),

		Features,

		Conformance,
	}
}

/// Build a pure test core around the given profile snapshots.
fn Core_With_Profiles(Profiles:Vec<FeatureSnapshot>) -> Core {
	let Count = Profiles.len();

	Core {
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
			Profiles:Count,

			Features:Registry::Features().len(),

			Capabilities:Registry::Capabilities().len(),

			ReactorProfiles:0,

			EnabledFeatures:0,

			NativeStrategies:0,

			UpstreamShimStrategies:0,
		},

		Digest:"a".repeat(64),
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

	assert_eq!(Members.len(), 44);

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

	// Synthetic negative-control rows use the canonical `FeatureRow::DEFAULT`
	// fields; the row constructors are tested in `FeatureCore::Tests` inside
	// the canonical registry crate.
	Features.push(FeatureRow {
		ID:"UnknownCapabilityRequirement",
		Summary:"test row naming an unknown capability",
		Requires:&["Tier.NotACapability"],
		..FeatureRow::DEFAULT
	});

	Features.push(FeatureRow {
		ID:"UnknownTierRequirement",
		Summary:"test row naming an unknown tier capability",
		Tiers:&["NotACapability=On"],
		..FeatureRow::DEFAULT
	});

	Features.push(FeatureRow {
		ID:"DisallowedTierValue",
		Summary:"test row naming a disallowed capability value",
		Tiers:&["WebSocket=NotAValue"],
		..FeatureRow::DEFAULT
	});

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
			&& Rust.contains("\tSHIM_NON_REACTOR,")
			&& Rust.contains("Implementation:Text(STRINGS, FEATURE_IMPLEMENTATION, Index)"),
		"FeatureDef must carry the shared implementation once through the pool"
	);

	assert!(
		Rust.contains("const STRINGS:&[&'static str] = &[")
			&& Rust.contains(
				"const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize)"
			)
			&& Rust.contains("const fn Build_Features() -> [FeatureDef;")
			&& Rust.contains("const fn Build_Capabilities() -> [CapabilityDef;")
			&& Rust.contains("const fn Build_Profiles() -> [ProfileSnapshot;")
			&& Rust.contains("pub const FEATURES:&[FeatureDef] = &Build_Features();")
			&& Rust.contains(
				"pub const CAPABILITIES:&[CapabilityDef] = &Build_Capabilities();"
			)
			&& Rust.contains(
				"pub const PROFILES:&[ProfileSnapshot] = &Build_Profiles();"
			),
		"missing compact pooled Rust row tables"
	);

	assert!(
		Rust.contains(
			"Profiles:FEATURE_PROFILES[FEATURE_PROFILES_COLUMN[Index] as usize]"
		) && Rust.contains(
			"Values:CAPABILITY_VALUES[CAPABILITY_VALUES_COLUMN[Index] as usize]"
		) && Rust.contains(
			"Enabled:PROFILE_ENABLED[PROFILE_ENABLED_COLUMN[Index] as usize]"
		) && Rust.contains(
			"Inactive:PROFILE_INACTIVE[PROFILE_INACTIVE_COLUMN[Index] as usize]"
		) && Rust.contains(
			"Capabilities:PROFILE_CAPABILITIES[PROFILE_CAPABILITIES_COLUMN[Index] as usize]"
		) && Rust.contains(
			"CargoFeatures:PROFILE_CARGO_FEATURES[PROFILE_CARGO_FEATURES_COLUMN[Index] as usize]"
		),
		"compact builders must reference shared list tables"
	);

	assert!(
		Rust.contains("FEATURE_INDEX.partition_point")
			&& Rust.contains("CAPABILITY_INDEX.partition_point")
			&& Rust.contains("PROFILE_INDEX.partition_point"),
		"lookups must binary-search sorted index tables"
	);

	assert!(
		!Rust.contains("Owner:\"Mountain\"")
			&& Rust.matches("\t\"Mountain\",").count() == 1,
		"shared pool must emit repeated owner strings once"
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
		Compact.contains(
			"export const CapabilityNames: readonly CapabilityName[] = Object.values(CapabilityName);"
		) && Compact.contains("return Object.hasOwn(CapabilityName, Value);")
			&& !Compact.contains(
				"export const CapabilityNames: readonly CapabilityName[] = [\n"
			),
		"capability names must derive from CapabilityName without a duplicated name array"
	);

	assert!(
		Compact.contains("const CapabilityDomainNames: readonly string[] = [")
			&& Compact.contains("const CapabilityDomainIndices: readonly number[] = [")
			&& Compact.contains("const CapabilityDefaultIndices: readonly number[] = [")
			&& Compact.contains(
				"const CapabilityValueRows: readonly (readonly string[])[] = ["
			)
			&& Compact.contains(
				"const BuildCapabilityRecord = <Value>(Values: readonly Value[]): Readonly<Record<CapabilityName, Value>> =>"
			)
			&& Compact.contains(
				"export const CapabilityDomain: Readonly<Record<CapabilityName, string>> = BuildCapabilityRecord(CapabilityDomainIndices.map((Index): string => CapabilityDomainNames[Index]!));"
			)
			&& Compact.contains(
				"export const CapabilityDefault: Readonly<Record<CapabilityName, string>> = BuildCapabilityRecord(CapabilityValueRows.map((Values, Index): string => Values[CapabilityDefaultIndices[Index]!]!));"
			)
			&& Compact.contains(
				"export const CapabilityValues: Readonly<Record<CapabilityName, readonly string[]>> = BuildCapabilityRecord(CapabilityValueRows);"
			)
			&& !Compact.contains("\tRemoteProcedureCall: \"Transport\",")
			&& !Compact.contains("\tRemoteProcedureCall: \"gRPC\","),
		"capability maps must derive from compact domain/default/value rows aligned to CapabilityNames"
	);

	assert!(
		TypeScript.contains("export * from \"./Capability.js\";")
			&& TypeScript.contains(
				"import { CapabilityNames, CapabilityValues, IsCapabilityName } from \"./Capability.js\";"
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
		TypeScript.contains("const FeatureNameRows = [")
			&& TypeScript.contains("export const FeatureName = Object.fromEntries(")
			&& TypeScript.contains(
				") as { readonly [Key in (typeof FeatureNameRows)[number]]: Key };"
			)
			&& !TypeScript.contains("export const FeatureName = {")
			&& TypeScript.contains(
				"export const FeatureNames: readonly FeatureName[] = Object.values(FeatureName);"
			)
			&& TypeScript.contains(
				"export const ProfileNames: readonly string[] = Object.keys(ProfileFlavor);"
			)
			&& TypeScript.contains("export const ProfileKind:")
			&& TypeScript.contains("export const ProfileBuild:")
			&& TypeScript.contains("export const ProfileFlavor:")
			&& TypeScript.contains("export const ProfileCapabilities:")
			&& TypeScript.contains("export function CapabilityValue(")
			&& TypeScript.contains("export function IsFeatureName("),
		"missing TypeScript profile/kind/flavor/build/capability queries or feature-name derivation"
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
		TypeScript.contains("const ProfileStrings: readonly string[] = ")
			&& TypeScript.contains(
				"const ProfileKindRows: readonly (readonly [number, number, number, number])[] = ["
			)
			&& TypeScript.contains(
				"const CargoFeatureRows: readonly (readonly number[])[] = ["
			)
			&& TypeScript.contains(
				"const ProfileCapabilityRows: readonly (readonly number[])[] = ["
			)
			&& TypeScript.contains("const CapabilityOrder: readonly number[] = [")
			&& TypeScript.contains(
				"const ProfileFeatureRows: readonly (readonly number[])[] = ["
			)
			&& TypeScript.contains(
				"const ProfileRows: readonly ProfileRow[] = ["
			)
			&& TypeScript.contains(
				"type ProfileRow = readonly [number, number, number, number, number, number, number, number];"
			)
			&& TypeScript.contains(
				"const ProfileMap = <Value>(Select: (Row: ProfileRow, Index: number) => Value): Record<string, Value> =>"
			)
			&& TypeScript.contains(
				"const ResolveFeatureNames = (Indices: readonly number[]): string[] => Indices.map((Each): string => FeatureNames[Each]!);"
			),
		"missing compact profile row tables"
	);

	assert!(
		TypeScript.contains(
			"const ProfileStrings: readonly string[] = \"debug|test|dev|Tauri|Bundled|CocoonNode|TauriIPC\".split(\"|\");"
		) && TypeScript.contains(
			"const ProfileKindRows: readonly (readonly [number, number, number, number])[] = [\n\t[3, 4, 5, 6],\n];"
		) && TypeScript.contains(
			"const ProfileCapabilityRows: readonly (readonly number[])[] = [\n\t[0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0],\n];"
		) && TypeScript.contains(
			"const CapabilityOrder: readonly number[] = [29, 10, 8, 20, 9, 12, 30, 13, 31, 14, 3, 6, 4, 5, 1, 17, 21, 2, 27, 15, 24, 11, 23, 0, 19, 7, 22, 26, 28, 16, 18, 25, 32];"
		) && TypeScript.contains("\t[0, 1, 0, 0, 2, 0, 0, 0],")
			&& TypeScript.contains("\t[0, 1, 1, 0, 2, 1, 0, 0],"),
		"compact profile rows must preserve profile order and shared table references"
	);

	let Profile_Section = TypeScript
		.split("const ProfileRows:")
		.nth(1)
		.expect("profile rows section")
		.split("];")
		.next()
		.expect("profile rows end");

	assert_eq!(
		Profile_Section.matches("],\n").count(),
		2,
		"one compact profile row per profile snapshot"
	);

	assert_eq!(
		TypeScript.matches("\"FeatureCore\"").count(),
		1,
		"feature identifiers must be emitted once in FeatureNameRows"
	);

	assert_eq!(
		TypeScript.matches("\"debug|").count(),
		1,
		"profile base names must be emitted once in ProfileStrings"
	);

	assert_eq!(
		TypeScript.matches("|Tauri|").count(),
		1,
		"shared kind strings must be emitted once in ProfileStrings"
	);

	assert!(
		TypeScript.contains(
			"export const ProfileFlavor: Record<string, string> = ProfileMap((Row, _Index) => ProfileStrings[Row[1]]!);"
		) && TypeScript.contains(
			"export const ProfileReactor: Record<string, boolean> = ProfileMap((Row, _Index) => Row[2] === 1);"
		) && TypeScript.contains(
			"export const ProfileBase: Record<string, string> = ProfileMap((Row, _Index) => ProfileStrings[Row[0]]!);"
		) && TypeScript.contains(
			"export const ProfileKind: Record<string, ProfileKind> = ProfileMap((Row, _Index) => {"
		) && TypeScript.contains(
			"export const ProfileBuild: Record<string, ProfileBuild> = ProfileMap((Row, _Index) => ({ CargoProfile: ProfileStrings[Row[4]]!, Reactor: Row[2] === 1, CargoFeatures: ResolveFeatureNames(CargoFeatureRows[Row[5]]!) }));"
		) && TypeScript.contains(
			"export const ProfileCapabilities: Record<string, Record<string, string>> = ProfileMap((Row, _Index) => {"
		) && TypeScript.contains(
			"export const ProfileFeatures: Record<string, readonly string[]> = ProfileMap((Row, _Index) => ResolveFeatureNames(ProfileFeatureRows[Row[7]]!));"
		) && TypeScript.contains(
			"const ProfileMap = <Value>(Select: (Row: ProfileRow, Index: number) => Value): Record<string, Value> =>"
		) && TypeScript.contains(
			"Object.fromEntries(ProfileRows.map((Row, Index): [string, Value] => [ProfileNameOf(Row, Index), Select(Row, Index)]));"
		) && TypeScript.contains("\tconst Kind = ProfileKindRows[Row[3]]!;")
			&& TypeScript.contains(
				"return { Shell: ProfileStrings[Kind[0]]!, Workbench: ProfileStrings[Kind[1]]!, ExtensionHost: ProfileStrings[Kind[2]]!, Transport: ProfileStrings[Kind[3]]! };"
			)
			&& TypeScript.contains("\tconst Values = ProfileCapabilityRows[Row[6]]!;")
			&& TypeScript.contains(
				"return Object.fromEntries(CapabilityOrder.map((Index): [string, string] => [CapabilityNames[Index]!, CapabilityValues[CapabilityNames[Index]!]![Values[Index]!]!]));"
			),
		"profile maps must derive from the compact profile rows"
	);

	assert!(
		!TypeScript.contains("CargoFeatures_")
			&& !TypeScript.contains("ProfileCapabilities_")
			&& !TypeScript.contains("ProfileFeatures_")
			&& !TypeScript.contains("\t\"debug\": \"test\",")
			&& !TypeScript.contains("\t\"debug\": { Shell:")
			&& !TypeScript.contains("\t\"debug\": { ...ProfileCapabilities_")
			&& !TypeScript.contains("{ ...ProfileKindRows[Row[4]]! }")
			&& !TypeScript.contains("{ ...ProfileCapabilityRows[Row[7]]! }"),
		"profile maps must not repeat per-profile literals or internal table constants"
	);

	for (Key, Path) in [
		("Mountain.FeatureCore.Manifest", Contract::RuntimeModule),
		("Sky.FeatureCore.Defines", Contract::DefinesModule),
		("Common.FeatureCore.Capability", Contract::CapabilityTypeScriptModule),
		("Common.FeatureCore.Runtime", Contract::RuntimeTypeScriptModule),
		("Mountain.FeatureCore.ServicePlan", Contract::ServicePlanModule),
		(
			"Common.FeatureCore.ServicePlan",
			Contract::ServicePlanTypeScriptModule,
		),
		(
			"Mountain.FeatureCore.ProfileSurfaces",
			Contract::ProfileSurfacesModule,
		),
		(
			"Common.FeatureCore.ProfileSurfaces",
			Contract::ProfileSurfacesTypeScriptModule,
		),
	] {
		assert!(
			Contract::Projections
				.iter()
				.any(|&(Projection_Key, Projection_Path, ..)| {
					Projection_Key == Key && Projection_Path == Path
				}),
			"missing FeatureCore projection {Key}"
		);
	}

	let Defines = Render::Render_TS(&Core);

	assert!(
		Defines.contains(
			"export * from \"@codeeditorland/common/Generated/FeatureCore/Runtime.js\";"
		) && !Defines.contains("export const ProfileFlavor")
			&& !Defines.contains("export const ProfileKind")
			&& !Defines.contains("export const CapabilityName")
			&& !Defines.contains("export const CapabilityNames")
			&& !Defines.contains("export const FeatureName"),
		"Sky defines must re-export the one Common runtime API without a second table"
	);

	assert!(
		!TypeScript.contains("__LAND_TEMPLATE_")
			&& !Compact.contains("__LAND_TEMPLATE_")
			&& !Defines.contains("__LAND_TEMPLATE_"),
		"generated projections must not retain template placeholders"
	);

	assert_eq!(
		Render::Render_Runtime_TS(&Core),
		TypeScript,
		"runtime TypeScript projection must be deterministic"
	);

	assert_eq!(
		Render::Render_Capability_TS(&Core),
		Compact,
		"capability TypeScript projection must be deterministic"
	);

	assert_eq!(
		Render::Render_TS(&Core),
		Defines,
		"Sky defines projection must be deterministic"
	);

	assert!(
		TypeScript.contains(
			"const ProfileNameOf = (Row: (typeof ProfileRows)[number], _Index: number): string => ProfileStrings[Row[0]]! + (Row[2] === 1 ? \"-reactor\" : \"\");"
		) && TypeScript.matches("ProfileNameOf(Row, Index)").count() == 1
			&& TypeScript.matches("\t[0, 1, 0, 0, 2, 0, 0, 0],").count() == 1
			&& TypeScript.matches("\t[0, 1, 1, 0, 2, 1, 0, 0],").count() == 1,
		"base/reactor naming rule must fold profile names without repeating rows"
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

	let mut Index_Of:BBTreeMap<String, u8> = BBTreeMap::new();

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


#[test]
fn Render_Runtime_TS_Dedupes_Shared_Profile_Tables() {
	let mut First = Snapshot("alpha", "alpha", false);

	let mut Second = Snapshot("alpha-reactor", "alpha", true);

	First.Shell = String::from("Browser");

	First
		.Capabilities
		.insert(String::from("IPC"), String::from("Node"));

	First.Features[0].Enabled = !First.Features[0].Enabled;

	let TypeScript =
		Render::Render_Runtime_TS(&Core_With_Profiles(vec![First, Second]));

	assert!(
		TypeScript.contains(
			"const ProfileStrings: readonly string[] = \"alpha|test|dev|Browser|Bundled|CocoonNode|TauriIPC|Tauri\".split(\"|\");"
		) && TypeScript.contains(
			"const ProfileKindRows: readonly (readonly [number, number, number, number])[] = [\n\t[3, 4, 5, 6],\n\t[7, 4, 5, 6],\n];"
		) && TypeScript.contains("\t[0, 1, 0, 0, 2, 0, 0, 0],")
			&& TypeScript.contains("\t[0, 1, 1, 1, 2, 1, 1, 1],"),
		"shared profile tables must keep one row per distinct kind and reference set"
	);

	let Capability_Section = TypeScript
		.split("const ProfileCapabilityRows:")
		.nth(1)
		.expect("capability rows section")
		.split("];")
		.next()
		.expect("capability rows end");

	assert_eq!(
		Capability_Section.matches("],\n").count(),
		2,
		"distinct profile capability sets must emit two shared rows"
	);

	let Feature_Section = TypeScript
		.split("const ProfileFeatureRows:")
		.nth(1)
		.expect("feature rows section")
		.split("];")
		.next()
		.expect("feature rows end");

	assert_eq!(
		Feature_Section.matches("],\n").count(),
		2,
		"distinct enabled feature sets must emit two shared rows"
	);

	assert_eq!(
		TypeScript.matches("ProfileNameOf(Row, Index)").count(),
		1,
		"base/reactor naming rule must fold every profile map key"
	);
}

#[test]
fn Render_Runtime_TS_Falls_Back_To_Explicit_Profile_Names() {
	let Profiles = vec![
		Snapshot("alpha", "beta", false),
		Snapshot("gamma", "beta", true),
	];

	let TypeScript = Render::Render_Runtime_TS(&Core_With_Profiles(Profiles));

	assert!(
		TypeScript.contains(
			"const ProfileNameRows: readonly string[] = [\n\t\"alpha\",\n\t\"gamma\",\n];"
		) && TypeScript.contains(
			"const ProfileNameOf = (_Row: (typeof ProfileRows)[number], Index: number): string => ProfileNameRows[Index]!;"
		) && !TypeScript.contains("ProfileStrings[Row[0]]! + (Row[2] === 1"),
		"non-conforming profile names must fall back to explicit name rows"
	);

	assert!(
		TypeScript.contains(
			"return { Shell: ProfileStrings[Kind[0]]!, Workbench: ProfileStrings[Kind[1]]!, ExtensionHost: ProfileStrings[Kind[2]]!, Transport: ProfileStrings[Kind[3]]! };"
		) && TypeScript.contains(
			"export const ProfileBuild: Record<string, ProfileBuild> = ProfileMap((Row, _Index) => ({ CargoProfile: ProfileStrings[Row[4]]!, Reactor: Row[2] === 1, CargoFeatures: ResolveFeatureNames(CargoFeatureRows[Row[5]]!) }));"
		),
		"fallback profile maps must key through the explicit name rows"
	);
}

#[test]
fn Render_Runtime_TS_Handles_No_Profiles() {
	let TypeScript = Render::Render_Runtime_TS(&Core_With_Profiles(Vec::new()));

	assert!(
		TypeScript.contains(
			"const ProfileRows: readonly ProfileRow[] = [\n];"
		) && TypeScript.contains(
			"const ProfileNameOf = (Row: (typeof ProfileRows)[number], _Index: number)"
		) && !TypeScript.contains("ProfileNameRows"),
		"empty profile cores must emit an empty row table with the rule name helper"
	);
}

#[test]
fn Render_Respects_Reordered_Core_Capabilities() {
	let mut Core = Core_With_Profiles(vec![Snapshot("debug", "debug", false)]);

	Core.Capabilities.reverse();

	let Compact = Render::Render_Capability_TS(&Core);

	let TypeScript = Render::Render_Runtime_TS(&Core);

	assert!(
		Compact.contains(
			"export const CapabilityName = {\n\tWebSocket: \"WebSocket\",\n\tExtensionHost: \"ExtensionHost\",\n\tEncryption: \"Encryption\","
		),
		"capability vocabulary must preserve the core capability order"
	);

	assert!(
		TypeScript.contains(
			"const CapabilityOrder: readonly number[] = [3, 22, 24, 12, 23, 20, 2, 19, 1, 18, 29, 26, 28, 27, 31, 15, 11, 30, 5, 17, 8, 21, 9, 32, 13, 25, 10, 6, 4, 16, 14, 7, 0];"
		) && TypeScript.contains(
			"const ProfileCapabilityRows: readonly (readonly number[])[] = [\n\t[0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0],\n];"
		),
		"profile capability rows and order must follow the core capability order"
	);
}

#[test]
fn Render_Preserves_Profile_Insertion_Order() {
	let Forward = Render::Render_Runtime_TS(&Core_With_Profiles(vec![
		Snapshot("alpha", "alpha", false),
		Snapshot("alpha-reactor", "alpha", true),
	]));

	let Reversed = Render::Render_Runtime_TS(&Core_With_Profiles(vec![
		Snapshot("alpha-reactor", "alpha", true),
		Snapshot("alpha", "alpha", false),
	]));

	assert!(
		Forward.contains("\t[0, 1, 0, 0, 2, 0, 0, 0],\n\t[0, 1, 1, 0, 2, 1, 0, 0],")
			&& Reversed.contains("\t[0, 1, 1, 0, 2, 0, 0, 0],\n\t[0, 1, 0, 0, 2, 1, 0, 0],"),
		"compact profile rows must follow the core profile insertion order"
	);
}

#[test]
fn Capability_Strategy_And_Tier_Default_Agree() {
	let Capabilities = Registry::Capabilities();

	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let (Invariants, _) =
		Validate::Fn(Registry::Features(), Capabilities, &Profiles, &Manifests());

	let Aligned = Invariants
		.iter()
		.find(|Each| Each.ID == "capability-strategy-tier-alignment")
		.expect("capability-strategy-tier-alignment invariant");

	assert!(
		Aligned.Ok,
		"capability strategy/tier mismatch: {}",
		Aligned.Detail
	);

	// Negative control: a Mountain-default capability using the upstream shim
	// fails unless an explicit typed rationale explains the exception.
	let mut Broken:Vec<CapabilityRow> = Capabilities.to_vec();

	let Search = Broken
		.iter_mut()
		.find(|Each| Each.Name == "Search")
		.expect("Search row");

	*Search = CapabilityRow {
		Strategy:Strategy::UpstreamTypeScriptShim,
		..*Search
	};

	let (Invariants, _) =
		Validate::Fn(Registry::Features(), &Broken, &Profiles, &Manifests());

	let Aligned = Invariants
		.iter()
		.find(|Each| Each.ID == "capability-strategy-tier-alignment")
		.expect("capability-strategy-tier-alignment invariant");

	assert!(
		!Aligned.Ok && Aligned.Detail.contains("Search"),
		"Mountain default with shim strategy must be rejected: {}",
		Aligned.Detail
	);

	let mut Rationale:Vec<CapabilityRow> = Capabilities.to_vec();

	let Search = Rationale
		.iter_mut()
		.find(|Each| Each.Name == "Search")
		.expect("Search row");

	*Search = CapabilityRow {
		Strategy:Strategy::UpstreamTypeScriptShim,
		TierRationale:"explicit typed exception for test",
		..*Search
	};

	let (Invariants, _) = Validate::Fn(
		Registry::Features(),
		&Rationale,
		&Profiles,
		&Manifests(),
	);

	let Aligned = Invariants
		.iter()
		.find(|Each| Each.ID == "capability-strategy-tier-alignment")
		.expect("capability-strategy-tier-alignment invariant");

	assert!(
		Aligned.Ok,
		"explicit TierRationale must explain the exception: {}",
		Aligned.Detail
	);
}

#[test]
fn Tier_Gate_Agreement_Checks_Gates_Environment_Defaults_And_Derived_Resolver() {
	let Capabilities = Registry::Capabilities();

	let Gated:Vec<&str> = Capabilities
		.iter()
		.filter(|Each| Each.TierGate == TierGate::Routed)
		.map(|Each| Each.Name)
		.collect();

	let Environment:Vec<(String, String)> = Capabilities
		.iter()
		.map(|Each| (Each.Name.to_string(), Each.Default.to_string()))
		.collect();

	let Resolver = "let Gate = crate::Generated_FeatureCore_ServicePlan::Find(Capability).map(|Row| Row.TierGate); crate::Generated_FeatureCore::Runtime::Capability::Resolve(Capability);";

	assert!(
		Validate::Tier_Agreement_Problems(Capabilities, &Gated, &Environment, Resolver)
			.is_empty(),
		"registry gates, environment defaults and derived resolver must agree"
	);

	// Negative control: a missing gate for a Routed capability.
	let Missing:Vec<&str> = Gated
		.iter()
		.copied()
		.filter(|Name| *Name != "Search")
		.collect();

	let Problems =
		Validate::Tier_Agreement_Problems(Capabilities, &Missing, &Environment, Resolver);

	assert!(
		Problems.iter().any(|Each| Each.contains("Search")),
		"missing Search gate must be reported: {Problems:?}"
	);

	// Negative control: a hand-authored fallback in the resolver.
	let Problems = Validate::Tier_Agreement_Problems(
		Capabilities,
		&Gated,
		&Environment,
		"match option_env!(\"TierTasks\") { None => \"Node\" }",
	);

	assert!(
		Problems.iter().any(|Each| Each.contains("option_env!")),
		"hand-authored fallback must be rejected: {Problems:?}"
	);

	// Negative control: Hosted environment registry default drift.
	let mut Drifted = Environment.clone();

	if let Some(Row) = Drifted.iter_mut().find(|(Name, _)| Name == "Storage") {
		Row.1 = String::from("Node");
	}

	let Problems =
		Validate::Tier_Agreement_Problems(Capabilities, &Gated, &Drifted, Resolver);

	assert!(
		Problems.iter().any(|Each| Each.contains("TierStorage")),
		"environment default drift must be reported: {Problems:?}"
	);

	// Gate parsing skips comments and rejects non-literal keys.
	let Parsed = Validate::Gated_Capabilities(
		"// FamilyRoutesToNode(\"ignored\")\nif FamilyRoutesToNode(\"storage\") {}\n",
	)
	.expect("parse gates");

	assert_eq!(Parsed, vec!["Storage"]);

	assert!(Validate::Gated_Capabilities("if FamilyRoutesToNode(storage) {}").is_err());

	assert!(Validate::Gated_Capabilities("if FamilyRoutesToNode(\"notAPrefix\") {}").is_err());

	// Environment registry parser reads tier! rows.
	let Rows = Validate::Tier_Environment_Defaults(
		"tier!(\"TierStorage\" | ReadTierStorage | \"Mountain\" | \"Storage tier.\"),",
	);

	assert_eq!(
		Rows,
		vec![(String::from("Storage"), String::from("Mountain"))]
	);
}

#[test]
fn Service_Plan_And_Surface_Classification_Agree_For_Transport_And_Storage() {
	use ::FeatureCore::Service;

	let Core = Core_With_Profiles(Vec::new());

	let Rows = super::ServicePlan::Rows(&Core);

	let Row_Of = |Name:&str| {
		Rows.iter()
			.find(|Row| Row.Service == Name)
			.unwrap_or_else(|| panic!("missing service plan row `{Name}`"))
	};

	for (Name, Domain, Tier, Owner) in [
		("RemoteProcedureCall", "Transport", "gRPC", "Vine"),
		("IPC", "Transport", "Mountain", "Mountain"),
		("Storage", "Host", "Mountain", "Mountain"),
	] {
		let Row = Row_Of(Name);

		assert_eq!(Row.Domain, Domain, "{Name} domain");

		assert_eq!(Row.TierDefault, Tier, "{Name} tier default");

		assert_eq!(Row.Host, "RustHost", "{Name} host");

		assert_eq!(Row.Owner, Owner, "{Name} Rust host owner");

		assert_eq!(
			Row.OwnerCrate,
			format!("Library{Owner}"),
			"{Name} owner crate"
		);

		assert_eq!(
			Row.Strategy,
			"rust-native-host-boundary",
			"{Name} strategy"
		);

		assert!(
			Service::Is_Rust_Owner(Row.Owner),
			"{Name} RustHost capability must name a Rust owner"
		);

		assert_ne!(Row.Owner, "Wind", "{Name} must not name a TS shim as Rust host");

		assert!(Row.FollowUp.starts_with("Rust-eligible:"), "{Name} follow-up");
	}

	assert_eq!(Row_Of("IPC").OperationClass, "Relay.Request");

	assert_eq!(Row_Of("Storage").OperationClass, "Rpc.Request");

	assert_eq!(
		Service::Surface_Kind_Of("RemoteProcedureCall", "Transport", "gRPC", Strategy::RustNativeHostBoundary),
		Common::Surface::Kind::Enum::ExternalProtocol
	);

	assert_eq!(
		Service::Surface_Kind_Of("IPC", "Transport", "Mountain", Strategy::RustNativeHostBoundary),
		Common::Surface::Kind::Enum::HostBoundaryIPC
	);

	assert_eq!(
		Service::Surface_Kind_Of("Storage", "Host", "Mountain", Strategy::RustNativeHostBoundary),
		Common::Surface::Kind::Enum::State
	);

	assert_eq!(
		Service::Pattern_Of("RemoteProcedureCall", "Transport", "gRPC", Strategy::RustNativeHostBoundary),
		Common::Surface::Pattern::Enum::RequestResponse
	);

	assert_eq!(
		Service::Pattern_Of("IPC", "Transport", "Mountain", Strategy::RustNativeHostBoundary),
		Common::Surface::Pattern::Enum::Command
	);

	assert_eq!(
		Service::Pattern_Of("Storage", "Host", "Mountain", Strategy::RustNativeHostBoundary),
		Common::Surface::Pattern::Enum::StateSnapshot
	);

	// Negative controls: a Rust host boundary never resolves to the Wind shim,
	// while a stock transport shim resolves to Wind and an external tier to External.
	assert_eq!(
		Service::Owner_For_Value("Transport", "Mountain", "RustHost"),
		"Mountain"
	);

	assert_eq!(
		Service::Owner_For_Value("Transport", "HandRolled", "StockTSNode"),
		"Wind"
	);

	assert_eq!(
		Service::Owner_For_Value("Transport", "Node", "ExternalService"),
		"External"
	);

	for Strategy_Value in [
		Strategy::UpstreamTypeScriptShim,
		Strategy::RustNativeHostBoundary,
		Strategy::RustNativePerformance,
		Strategy::Cocoon,
		Strategy::Extension,
		Strategy::TauriCommand,
		Strategy::OS,
	] {
		assert_eq!(
			Service::Strategy_Parse(Strategy_Value.Key()),
			Some(Strategy_Value),
			"strategy key round-trip"
		);
	}
}

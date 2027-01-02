//! # FeatureCore::Tests: opt-in unit tests for the unified feature core
//!
//! ## Contract
//!
//! - Pure behavior tests over `Registry` (declarations, umbrella membership,
//!   default strategy, tier mapping), `Validate::Fn` (synthetic manifests) and
//!   the renderers (determinism, coverage, ordering, deduplication, fallback);
//!   no literal output snapshots and no filesystem or repository reads.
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

#[test]
fn Capability_Policy_Table_Agrees_With_Registry_Rows() {
	let Capabilities = Registry::Capability::Capabilities::Fn();

	let Problems = ::FeatureCore::CapabilityPolicy::Problems(Capabilities);

	assert!(Problems.is_empty(), "capability policy problems: {Problems:?}");

	assert_eq!(
		::FeatureCore::CapabilityPolicy::TABLE.len(),
		Capabilities.len(),
		"one requirement row per declared capability"
	);
}

#[test]
fn Capability_Policy_Problems_Report_Drift() {
	let Capabilities = Registry::Capability::Capabilities::Fn();

	let Mutated: Vec<CapabilityRow> = Capabilities
		.iter()
		.map(|Each| {
			let mut Row = *Each;

			if Row.Name == "RemoteProcedureCall" {
				Row.TierGate = TierGate::Routed;
			}

			Row
		})
		.collect();

	let Problems = ::FeatureCore::CapabilityPolicy::Problems(&Mutated);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.contains("TierGate") && Each.contains("RemoteProcedureCall")),
		"tier gate drift is reported: {Problems:?}"
	);

	let mut Extra: Vec<CapabilityRow> = Capabilities.to_vec();

	Extra.push(CapabilityRow::New("Unknown", "Host", "A", &["A"], "summary"));

	let Problems = ::FeatureCore::CapabilityPolicy::Problems(&Extra);

	assert!(
		Problems
			.iter()
			.any(|Each| Each.contains("`Unknown` has no requirement row")),
		"a capability without a requirement row is reported: {Problems:?}"
	);
}

fn Manifests() -> BBTreeMap<String, Vec<String>> {
	let mut Out: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for (Owner, _) in Registry::Manifest::Owners::Const {
		Out.insert(
			(*Owner).to_string(),
			Registry::Feature::Features::Fn()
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
fn Snapshot(Name: &str, Base: &str, Reactor: bool) -> FeatureSnapshot {
	let Capabilities: BBTreeMap<String, String> = Registry::Capability::Capabilities::Fn()
		.iter()
		.map(|Each| (Each.Name.to_string(), Each.Default.to_string()))
		.collect();

	let mut Features = Vec::new();

	for Row in Registry::Feature::Features::Fn() {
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
			ID: Row.ID.to_string(),
			Owner: Row.Owner.to_string(),
			Enabled,
			Reachable: true,
			Strategy: Row.Strategy,
			Availability,
			Implementation,
			Reason,
		});
	}

	let Conformance: Vec<::FeatureCore::Model::ConformanceHook> =
		Registry::Feature::Features::Fn()
			.iter()
			.zip(Features.iter())
			.filter(|(_, Row)| Row.Enabled)
			.map(|(Def, Row)| {
				::FeatureCore::Model::ConformanceHook {
					Feature: Def.ID.to_string(),
					Family: Def.TestHooks.join(","),
					Availability: Row.Availability,
					NonReactor: Def.NonReactor.to_string(),
					Reactor: Def.Reactor.to_string(),
				}
			})
			.collect();

	FeatureSnapshot {
		Schema: String::from("land.feature-snapshot/1"),

		Profile: Name.to_string(),

		Base: Base.to_string(),

		Flavor: String::from("test"),

		Shell: String::from("Tauri"),

		Workbench: String::from("Bundled"),

		ExtensionHost: String::from("CocoonNode"),

		Transport: String::from("TauriIPC"),

		Classification: String::new(),

		Reactor,

		CargoProfile: String::from("dev"),

		CargoFeatures: match Reactor {
			true => vec![String::from("ReactorBackend")],

			false => Vec::new(),
		},

		ProfileFeatures: Vec::new(),

		DerivedFeatures: Vec::new(),

		Capabilities,

		Defines: BBTreeMap::new(),

		Features,

		Conformance,
	}
}

/// Build a pure test core around the given profile snapshots.
fn Core_With_Profiles(Profiles: Vec<FeatureSnapshot>) -> Core {
	let Count = Profiles.len();

	Core {
		Schema: String::from("land.feature-core/1"),

		Version: Contract::Version.to_string(),

		Domain: Contract::DomainID.to_string(),

		Classification: String::new(),

		Features: Registry::Feature::Features::Fn().iter().map(Feature_Def).collect(),

		Capabilities: Registry::Capability::Capabilities::Fn()
			.iter()
			.map(Capability_Def)
			.collect(),

		Profiles,

		Invariants: Vec::new(),

		Gaps: Vec::new(),

		Counts: CountsRow {
			Profiles: Count,

			Features: Registry::Feature::Features::Fn().len(),

			Capabilities: Registry::Capability::Capabilities::Fn().len(),

			ReactorProfiles: 0,

			EnabledFeatures: 0,

			NativeStrategies: 0,

			UpstreamShimStrategies: 0,
		},

		Digest: "a".repeat(64),
	}
}

#[test]
fn Registry_Declares_Unique_Features_And_Capabilities() {
	let Features = Registry::Feature::Features::Fn();

	let Capabilities = Registry::Capability::Capabilities::Fn();

	assert!(!Features.is_empty(), "registry declares features");

	assert!(!Capabilities.is_empty(), "registry declares capabilities");

	let mut IDs: Vec<(&str, &str)> =
		Features.iter().map(|Each| (Each.Owner, Each.ID)).collect();

	IDs.sort();

	let Before = IDs.len();

	IDs.dedup();

	assert_eq!(Before, IDs.len(), "duplicate (Owner, ID) keys in registry");

	// Cross-owner Cargo names are distinct rows.
	assert!(Registry::Feature::Find_Of::Fn("Mountain", "MistDNS").is_some());

	assert!(Registry::Feature::Find_Of::Fn("Air", "MistDNS").is_some());

	assert!(Registry::Feature::Find_Of::Fn("Rest", "TestStage").is_some());

	assert!(Registry::Feature::Find_Of::Fn("Maintain", "TestStage").is_some());

	assert!(Registry::Feature::Find_Of::Fn("Air", "TestStage").is_none());

	let mut Names: Vec<&str> =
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
		Registry::Feature::Features::Fn()
			.iter()
			.filter(|Each| Each.Strategy == Strategy::UpstreamTypeScriptShim)
			.count()
			> 0,
		"no feature uses the default upstream shim strategy"
	);

	// Native Rust is reserved for the host boundary, build/control plane and
	// performance paths: every native row names a reactor/host implementation.
	for Row in Registry::Feature::Features::Fn() {
		assert!(
			!Row.NonReactor.trim().is_empty() && !Row.Reactor.trim().is_empty(),
			"{}: missing implementation",
			Row.ID
		);
	}
}

#[test]
fn Registry_Umbebrella_Members_Are_Reactor_Rows_And_Not_Overlapping() {
	let Members = Registry::Reactor::Umbrella_Members::Const;

	assert!(!Members.is_empty(), "umbrella members are declared");

	assert!(Registry::Reactor::Not_Umbrella::Const.is_empty());

	for Promoted in ["ReactorNotificationProgress", "ReactorGitProcess"] {
		assert!(
			Members.contains(&Promoted),
			"{Promoted} must be a ReactorBackend umbrella member"
		);
	}

	for Member in Members {
		let Row = Registry::Feature::Find::Fn(Member)
			.unwrap_or_else(|| panic!("missing umbrella member {Member}"));

		assert_eq!(Row.Owner, "Mountain");

		assert!(
			matches!(Row.Policy, Policy::Reactor | Policy::BuildOnly),
			"{Member} must be a Reactor*/BuildOnly row"
		);

		assert!(!Registry::Reactor::Not_Umbrella::Const.contains(Member));
	}

	let Umbrella = Registry::Feature::Find::Fn("ReactorBackend").unwrap();

	assert_eq!(Umbrella.Policy, Policy::ReactorUmbrella);

	assert_eq!(Umbrella.Requires, Members);
}

#[test]
fn Tier_Feature_Mapping_Matches_The_Canonical_Rows() {
	let Lookup = |Key: &str| -> Option<&'static str> {
		match Key {
			"TierWebSocket" => Some("Mist"),

			"MistDNS" => Some("1"),

			_ => None,
		}
	};

	assert_eq!(
		Registry::Tier::Feature_Of::Fn(Lookup),
		vec!["MistWebSocket", "MistDNS"]
	);

	assert!(Registry::Tier::Feature_Of::Fn(|_| None).is_empty());

	assert!(
		!Registry::Tier::Feature_Rows::Fn().is_empty(),
		"tier feature rows are declared"
	);
}

#[test]
fn Validate_Accepts_A_Registry_Shaped_Snapshot_And_Rejects_Drift() {
	let Features = Registry::Feature::Features::Fn();

	let Capabilities = Registry::Capability::Capabilities::Fn();

	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let Manifests = Manifests();

	let (Invariants, Gaps) =
		Validate::Fn(Features, Capabilities, &Profiles, &Manifests);

	let Failing: Vec<&str> = Invariants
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
fn Declared_Only_Cocoon_And_Grove_Features_Are_Removed() {
	// `cocoon` and `grove` had no Mountain consumer after the unreachable
	// `RPC::Service::Windows` tree was deleted: `grove` was declared-only and
	// unavailable, and `cocoon` gated no code. The rows, Cargo feature
	// declarations and report-order entries are removed together.
	for Name in ["cocoon", "grove"] {
		assert!(
			Registry::Feature::Find::Fn(Name).is_none(),
			"{Name} must not be a declared FeatureCore feature"
		);

		assert!(
			!Registry::Report::Order::Const.contains(&Name),
			"{Name} must not be in the report order"
		);
	}
}

#[test]
fn Graph_Projects_Closure_And_Publishes_Typed_Rows() {
	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let Core = Core {
		Schema: String::from("land.feature-core/1"),

		Version: Contract::Version.to_string(),

		Domain: String::from("Maintain.FeatureCore"),

		Classification: String::new(),

		Features: Registry::Feature::Features::Fn().iter().map(Feature_Def).collect(),

		Capabilities: Registry::Capability::Capabilities::Fn()
			.iter()
			.map(Capability_Def)
			.collect(),

		Profiles,

		Invariants: Vec::new(),

		Gaps: Vec::new(),

		Counts: CountsRow {
			Profiles: 2,

			Features: Registry::Feature::Features::Fn().len(),

			Capabilities: Registry::Capability::Capabilities::Fn().len(),

			ReactorProfiles: 1,

			EnabledFeatures: 0,

			NativeStrategies: 0,

			UpstreamShimStrategies: 0,
		},

		Digest: "a".repeat(64),
	};

	let Invariant = super::Graph::Invariant(&Core);

	assert!(Invariant.Ok, "graph invariant failed: {}", Invariant.Detail);

	let Rows = super::Graph::Rows(&Core);

	assert!(Rows.iter().all(|Each| {
		Each.Kind == Store::Derived::Kind::DerivedKindEnum::FeatureGraph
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
			Store::Derived::Kind::DerivedKindEnum::FeatureGraph,
		)
		.expect("read graph")
		.len(),
		Rows.len()
	);

	let _ = std::fs::remove_file(&Store_Path);
}

#[test]
fn Validate_Rejects_Unknown_Capabilities_And_Disallowed_Values() {
	let mut Features = Registry::Feature::Features::Fn().to_vec();

	// Synthetic negative-control rows use the canonical `FeatureRow::DEFAULT`
	// fields; the row constructors are tested in `FeatureCore::Tests` inside
	// the canonical registry crate.
	Features.push(FeatureRow {
		ID: "UnknownCapabilityRequirement",
		Summary: "test row naming an unknown capability",
		Requires: &["Tier.NotACapability"],
		..FeatureRow::DEFAULT
	});

	Features.push(FeatureRow {
		ID: "UnknownTierRequirement",
		Summary: "test row naming an unknown tier capability",
		Tiers: &["NotACapability=On"],
		..FeatureRow::DEFAULT
	});

	Features.push(FeatureRow {
		ID: "DisallowedTierValue",
		Summary: "test row naming a disallowed capability value",
		Tiers: &["WebSocket=NotAValue"],
		..FeatureRow::DEFAULT
	});

	let Capabilities = Registry::Capability::Capabilities::Fn();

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
		Validate::Fn(Registry::Feature::Features::Fn(), Capabilities, &Broken, &Manifests());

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
	let Core = Core_With_Profiles(vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	]);

	let Rust = Render::Render_Rust::Fn(&Core);

	let TypeScript = Render::Render_Runtime_TS::Fn(&Core);

	assert_eq!(
		Rust,
		Render::Render_Rust::Fn(&Core),
		"Rust render is deterministic"
	);

	assert_eq!(
		TypeScript,
		Render::Render_Runtime_TS::Fn(&Core),
		"TypeScript render is deterministic"
	);

	assert!(!Rust.is_empty() && !TypeScript.is_empty());

	for Capability in Registry::Capability::Capabilities::Fn() {
		assert!(
			Rust.contains(Capability.Name),
			"Rust capability {}",
			Capability.Name
		);

		assert!(
			TypeScript.contains(Capability.Name),
			"TypeScript capability {}",
			Capability.Name
		);
	}

	for Feature in Core.Features.iter().filter(|Each| Each.Owner == "Mountain")
	{
		assert!(
			Rust.contains(&format!("cfg!(feature = \"{}\")", Feature.ID)),
			"Rust feature gate {}",
			Feature.ID
		);
	}

	for Profile in Core.Profiles.iter() {
		assert!(Rust.contains(&Profile.Name), "Rust profile {}", Profile.Name);

		assert!(
			TypeScript.contains(&Profile.Name),
			"TypeScript profile {}",
			Profile.Name
		);
	}

	let mut Narrowed =
		Core_With_Profiles(vec![Snapshot("debug", "debug", false)]);

	Narrowed.Capabilities.truncate(1);

	assert_ne!(
		Render::Render_Rust::Fn(&Narrowed),
		Rust,
		"Rust render follows the capability set"
	);

	assert_ne!(
		Render::Render_Runtime_TS::Fn(&Narrowed),
		TypeScript,
		"TypeScript render follows the profile and capability set"
	);
}

#[test]
fn Compact_Profile_Indices_Round_Trip_Through_FeatureDef() {
	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let Core = Core {
		Schema: String::from("land.feature-core/1"),

		Version: Contract::Version.to_string(),

		Domain: Contract::DomainID.to_string(),

		Classification: String::new(),

		Features: Registry::Feature::Features::Fn().iter().map(Feature_Def).collect(),

		Capabilities: Registry::Capability::Capabilities::Fn()
			.iter()
			.map(Capability_Def)
			.collect(),

		Profiles,

		Invariants: Vec::new(),

		Gaps: Vec::new(),

		Counts: CountsRow {
			Profiles: 2,

			Features: Registry::Feature::Features::Fn().len(),

			Capabilities: Registry::Capability::Capabilities::Fn().len(),

			ReactorProfiles: 1,

			EnabledFeatures: 0,

			NativeStrategies: 0,

			UpstreamShimStrategies: 0,
		},

		Digest: "a".repeat(64),
	};

	let mut Index_Of: BBTreeMap<String, u8> = BBTreeMap::new();

	for (Index, Def) in Core.Features.iter().enumerate() {
		Index_Of.insert(format!("{}::{}", Def.Owner, Def.ID), Index as u8);
	}

	for Profile in &Core.Profiles {
		let (Enabled, Inactive) =
			Render::Compact_Profile::Fn(&Core, Profile, &Index_Of);

		assert!(!Enabled.is_empty(), "synthetic profile enables no feature");

		let Expected: Vec<&str> = Profile
			.Features
			.iter()
			.filter(|Each| Each.Enabled)
			.map(|Each| Each.ID.as_str())
			.collect();

		let Actual: Vec<&str> = Enabled
			.iter()
			.map(|Index| Core.Features[*Index as usize].ID.as_str())
			.collect();

		assert_eq!(Actual, Expected);

		let Expected_Inactive: Vec<&str> = Profile
			.Features
			.iter()
			.filter(|Each| {
				Each.Enabled && Each.Availability.Key() == "Unavailable"
			})
			.map(|Each| Each.ID.as_str())
			.collect();

		let Actual_Inactive: Vec<&str> = Inactive
			.iter()
			.map(|Index| Core.Features[*Index as usize].ID.as_str())
			.collect();

		assert_eq!(Actual_Inactive, Expected_Inactive);
	}
}

#[test]
fn Render_Runtime_TS_Dedupes_Shared_Profile_Tables() {
	let Mutated = || {
		let mut First = Snapshot("alpha", "alpha", false);

		First.Shell = String::from("Browser");

		First.Capabilities.insert(String::from("Logger"), String::from("Ring"));

		First.Features[0].Enabled = !First.Features[0].Enabled;

		First
	};

	let TypeScript = Render::Render_Runtime_TS::Fn(&Core_With_Profiles(vec![
		Mutated(),
		Snapshot("alpha-reactor", "alpha", true),
	]));

	assert_eq!(
		TypeScript,
		Render::Render_Runtime_TS::Fn(&Core_With_Profiles(vec![
			Mutated(),
			Snapshot("alpha-reactor", "alpha", true),
		])),
		"deduplicated render is deterministic"
	);

	assert_eq!(
		TypeScript.matches("const ProfileStrings:").count(),
		1,
		"one shared profile string table"
	);

	let Section_Rows = |Section: &str| -> usize {
		TypeScript
			.split(Section)
			.nth(1)
			.expect("section present")
			.split("];")
			.next()
			.expect("section end")
			.matches("],\n")
			.count()
	};

	assert_eq!(
		Section_Rows("const ProfileKindRows:"),
		2,
		"distinct profile kind/feature sets emit two shared rows"
	);

	assert_eq!(
		Section_Rows("const ProfileCapabilityRows:"),
		2,
		"distinct profile capability sets emit two shared rows"
	);

	assert_eq!(
		Section_Rows("const ProfileFeatureRows:"),
		2,
		"distinct enabled feature sets emit two shared rows"
	);

	assert_eq!(
		TypeScript.matches("ProfileNameOf(Row, Index)").count(),
		1,
		"the base/reactor naming rule folds every profile map key"
	);
}

#[test]
fn Render_Runtime_TS_Falls_Back_To_Explicit_Profile_Names() {
	let Profiles =
		vec![Snapshot("alpha", "beta", false), Snapshot("gamma", "beta", true)];

	let TypeScript = Render::Render_Runtime_TS::Fn(&Core_With_Profiles(Profiles));

	assert!(
		TypeScript.contains("ProfileNameRows"),
		"non-conforming profile names fall back to explicit name rows"
	);

	assert!(
		TypeScript.contains("\"alpha\"") && TypeScript.contains("\"gamma\""),
		"fallback rows carry every profile name"
	);

	assert!(
		!TypeScript.contains("ProfileStrings[Row[0]]! + (Row[2] === 1"),
		"non-conforming names never use the derived naming rule"
	);
}

#[test]
fn Render_Runtime_TS_Handles_No_Profiles() {
	let TypeScript = Render::Render_Runtime_TS::Fn(&Core_With_Profiles(Vec::new()));

	assert_eq!(
		TypeScript,
		Render::Render_Runtime_TS::Fn(&Core_With_Profiles(Vec::new())),
		"empty-profile render is deterministic"
	);

	assert!(
		TypeScript.contains("const ProfileRows: readonly ProfileRow[] = [\n];"),
		"empty profile cores emit an empty row table"
	);

	assert!(
		!TypeScript.contains("ProfileNameRows"),
		"empty profile cores emit no fallback name rows"
	);
}

#[test]
fn Render_Respects_Reordered_Core_Capabilities() {
	let Forward = Core_With_Profiles(vec![Snapshot("debug", "debug", false)]);

	let mut Reversed =
		Core_With_Profiles(vec![Snapshot("debug", "debug", false)]);

	Reversed.Capabilities.reverse();

	let Compact = Render::Render_Capability_TS::Fn(&Reversed);

	let TypeScript = Render::Render_Runtime_TS::Fn(&Reversed);

	let Start = Compact
		.find("export const CapabilityName = {")
		.expect("capability vocabulary");

	let Block = &Compact[Start..];

	let mut Cursor = 0usize;

	for Capability in Reversed.Capabilities.iter() {
		let Entry = format!("\t{}: \"{}\"", Capability.Name, Capability.Name);

		let At = Block[Cursor..].find(&Entry).unwrap_or_else(|| {
			panic!("capability {} in vocabulary", Capability.Name)
		});

		Cursor += At + Entry.len();
	}

	let Order = TypeScript
		.split("const CapabilityOrder: readonly number[] = [")
		.nth(1)
		.expect("capability order")
		.split(']')
		.next()
		.expect("order end");

	let mut Indices: Vec<usize> = Order
		.split(',')
		.map(|Each| Each.trim().parse::<usize>().expect("capability index"))
		.collect();

	let Count = Indices.len();

	Indices.sort();

	assert_eq!(
		Indices,
		(0..Count).collect::<Vec<_>>(),
		"capability order is a permutation of every capability index"
	);

	assert_ne!(
		Render::Render_Runtime_TS::Fn(&Forward),
		TypeScript,
		"capability reorder changes the emitted runtime"
	);
}

#[test]
fn Render_Preserves_Profile_Insertion_Order() {
	let Forward = Render::Render_Runtime_TS::Fn(&Core_With_Profiles(vec![
		Snapshot("alpha", "alpha", false),
		Snapshot("alpha-reactor", "alpha", true),
	]));

	let Reversed = Render::Render_Runtime_TS::Fn(&Core_With_Profiles(vec![
		Snapshot("alpha-reactor", "alpha", true),
		Snapshot("alpha", "alpha", false),
	]));

	assert_eq!(
		Forward,
		Render::Render_Runtime_TS::Fn(&Core_With_Profiles(vec![
			Snapshot("alpha", "alpha", false),
			Snapshot("alpha-reactor", "alpha", true),
		])),
		"profile render is deterministic"
	);

	assert_ne!(
		Forward, Reversed,
		"profile insertion order changes the emitted rows"
	);

	assert!(
		Forward.contains("alpha") && Reversed.contains("alpha"),
		"both orders carry the base profile"
	);

	assert!(
		Forward.contains("alpha-reactor") && Reversed.contains("alpha-reactor"),
		"both orders carry the reactor profile"
	);
}

#[test]
fn Capability_Strategy_And_Tier_Default_Agree() {
	let Capabilities = Registry::Capability::Capabilities::Fn();

	let Profiles = vec![
		Snapshot("debug", "debug", false),
		Snapshot("debug-reactor", "debug", true),
	];

	let (Invariants, _) = Validate::Fn(
		Registry::Feature::Features::Fn(),
		Capabilities,
		&Profiles,
		&Manifests(),
	);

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
	let mut Broken: Vec<CapabilityRow> = Capabilities.to_vec();

	let HTTPProxy = Broken
		.iter_mut()
		.find(|Each| Each.Name == "HTTPProxy")
		.expect("HTTPProxy row");

	*HTTPProxy = CapabilityRow {
		Default: "Mountain",

		Values: &["HandRolled", "Hyper", "Mountain"],

		Strategy: Strategy::UpstreamTypeScriptShim,
		..*HTTPProxy
	};

	let (Invariants, _) =
		Validate::Fn(Registry::Feature::Features::Fn(), &Broken, &Profiles, &Manifests());

	let Aligned = Invariants
		.iter()
		.find(|Each| Each.ID == "capability-strategy-tier-alignment")
		.expect("capability-strategy-tier-alignment invariant");

	assert!(
		!Aligned.Ok && Aligned.Detail.contains("HTTPProxy"),
		"Mountain default with shim strategy must be rejected: {}",
		Aligned.Detail
	);

	let mut Rationale: Vec<CapabilityRow> = Capabilities.to_vec();

	let HTTPProxy = Rationale
		.iter_mut()
		.find(|Each| Each.Name == "HTTPProxy")
		.expect("HTTPProxy row");

	*HTTPProxy = CapabilityRow {
		Default: "Mountain",

		Values: &["HandRolled", "Hyper", "Mountain"],

		Strategy: Strategy::UpstreamTypeScriptShim,

		TierRationale: "explicit typed exception for test",
		..*HTTPProxy
	};

	let (Invariants, _) =
		Validate::Fn(Registry::Feature::Features::Fn(), &Rationale, &Profiles, &Manifests());

	let Aligned = Invariants
		.iter()
		.find(|Each| Each.ID == "capability-strategy-tier-alignment")
		.expect("capability-strategy-tier-alignment invariant");

	assert!(
		Aligned.Ok,
		"explicit TierRationale must explain the exception: {}",
		Aligned.Detail
	);

	// Source-side pin for the restored Tasks capability: a Node-default
	// capability with a native strategy is rejected unless a typed rationale
	// explains why a Rust host runs a Node-routed tier. The declared Tasks row
	// is the stock TypeScript/Node external service and carries no rationale.
	let mut Tasks: Vec<CapabilityRow> = Capabilities.to_vec();

	let Task_Row = Tasks
		.iter_mut()
		.find(|Each| Each.Name == "Tasks")
		.expect("restored Tasks capability row");

	Task_Row.Strategy = Strategy::RustNativeHostBoundary;

	let (Invariants, _) =
		Validate::Fn(Registry::Feature::Features::Fn(), &Tasks, &Profiles, &Manifests());

	let Aligned = Invariants
		.iter()
		.find(|Each| Each.ID == "capability-strategy-tier-alignment")
		.expect("capability-strategy-tier-alignment invariant");

	assert!(
		!Aligned.Ok && Aligned.Detail.contains("Tasks"),
		"a Node-default native capability must be rejected without a rationale: {}",
		Aligned.Detail
	);
}

#[test]
fn Tier_Gate_Agreement_Checks_Gates_Environment_Defaults_And_Derived_Resolver()
{
	let Capabilities = Registry::Capability::Capabilities::Fn();

	let FileSystem = Capabilities
		.iter()
		.find(|Each| Each.Name == "FileSystem")
		.expect("FileSystem capability");

	assert_eq!(FileSystem.Default, "Layer2", "FileSystem default stays Layer2");

	assert_eq!(
		FileSystem.TierGate,
		TierGate::Routed,
		"FileSystem keeps its Routed tier gate"
	);

	assert!(
		FileSystem.Values.contains(&"Node"),
		"FileSystem Routed gate requires Node in its allowed values"
	);

	let Gated: Vec<&str> = Validate::Gated_Capabilities();

	let Environment: Vec<(String, String)> = Capabilities
		.iter()
		.map(|Each| (Each.Name.to_string(), Each.Default.to_string()))
		.collect();

	let Resolver = "let Gate = crate::Generated_FeatureCore_ServicePlan::Find(Capability).map(|Row| Row.TierGate); crate::Generated_FeatureCore::Runtime::Capability::Resolve(Capability);";

	assert!(
		Validate::Tier_Agreement_Problems(
			Capabilities,
			&Gated,
			&Environment,
			Resolver
		)
		.is_empty(),
		"registry gates, environment defaults and derived resolver must agree"
	);

	// Negative control: a missing gate for a Routed capability.
	let Missing: Vec<&str> =
		Gated.iter().copied().filter(|Name| *Name != "FileSystem").collect();

	let Problems = Validate::Tier_Agreement_Problems(
		Capabilities,
		&Missing,
		&Environment,
		Resolver,
	);

	assert!(
		Problems.iter().any(|Each| Each.contains("FileSystem")),
		"missing FileSystem gate must be reported: {Problems:?}"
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

	if let Some(Row) = Drifted.iter_mut().find(|(Name, _)| Name == "FileSystem")
	{
		Row.1 = String::from("Node");
	}

	let Problems = Validate::Tier_Agreement_Problems(
		Capabilities,
		&Gated,
		&Drifted,
		Resolver,
	);

	assert!(
		Problems.iter().any(|Each| Each.contains("TierFileSystem")),
		"environment default drift must be reported: {Problems:?}"
	);

	// Descriptor metadata negative controls: unknown and non-routed gated names.
	let mut Unknown = Gated.clone();

	Unknown.push("NoSuchCapability");

	let Problems = Validate::Tier_Agreement_Problems(
		Capabilities,
		&Unknown,
		&Environment,
		Resolver,
	);

	assert!(
		Problems.iter().any(|Each| Each.contains("unknown capability")),
		"unknown gated capability must be rejected: {Problems:?}"
	);

	let NonRouted = Capabilities
		.iter()
		.find(|Each| Each.TierGate != TierGate::Routed)
		.expect("a non-routed capability exists")
		.Name;

	let mut Wrongly_Gated = Gated.clone();

	Wrongly_Gated.push(NonRouted);

	let Problems = Validate::Tier_Agreement_Problems(
		Capabilities,
		&Wrongly_Gated,
		&Environment,
		Resolver,
	);

	assert!(
		Problems.iter().any(|Each| Each.contains("whose TierGate is")),
		"non-routed gated capability must be rejected: {Problems:?}"
	);

	assert_eq!(
		Validate::Gated_Capabilities(),
		vec![
			"Terminal",
			"OutputChannel",
			"Search",
			"TreeView",
			"FileSystem",
			"Model",
			"LanguageFeatures",
			"Debug",
			"Encryption",
			"Storage",
			"SCM"
		],
		"Descriptor DispatchGate rows map through Route::Tier in row order"
	);

	// Environment registry parser reads tier! rows.
	let Rows = Validate::Tier_Environment_Defaults(
		"tier!(\"TierStorage\" | ReadTierStorage | \"Mountain\" | \"Storage tier.\"),",
	);

	assert_eq!(Rows, vec![(String::from("Storage"), String::from("Mountain"))]);
}

#[test]
fn Service_Plan_And_Surface_Classification_Agree_For_Current_Capabilities() {
	use ::FeatureCore::Service;

	let Core = Core_With_Profiles(Vec::new());

	let Rows = super::ServicePlan::Rows(&Core);

	assert_eq!(
		Rows.iter().map(|Row| Row.Service.as_str()).collect::<Vec<_>>(),
		Registry::Capability::Capabilities::Fn()
			.iter()
			.map(|Each| Each.Name)
			.collect::<Vec<_>>(),
		"one service plan row per declared capability, in registry order"
	);

	let Row_Of = |Name: &str| {
		Rows.iter()
			.find(|Row| Row.Service == Name)
			.unwrap_or_else(|| panic!("missing service plan row `{Name}`"))
	};

	// The restored Tasks capability is one service-plan row, classified as the
	// stock external service rather than a Rust host.
	let Task_Row = Row_Of("Tasks");

	assert_eq!(Task_Row.Domain, "Host", "Tasks domain");

	assert_eq!(Task_Row.TierDefault, "Node", "Tasks tier default");

	assert_eq!(Task_Row.Host, "ExternalService", "Tasks host");

	assert_eq!(Task_Row.Owner, "External", "Tasks owner");

	assert!(
		Task_Row.OwnerCrate.is_empty(),
		"Tasks has no owning crate: {}",
		Task_Row.OwnerCrate
	);

	assert_eq!(
		Task_Row.Strategy, "upstream-typescript-shim",
		"Tasks strategy"
	);

	assert_eq!(Task_Row.TierGate.as_str(), "external", "Tasks TierGate");

	assert!(
		!Task_Row.FollowUp.starts_with("Rust-eligible:"),
		"Tasks is not a Rust-eligible service: {}",
		Task_Row.FollowUp
	);

	for (Name, Domain, Tier, Host, Owner, Strategy_Key, Operation_Class) in [
		(
			"RemoteProcedureCall",
			"Transport",
			"gRPC",
			"RustHost",
			"Vine",
			"rust-native-host-boundary",
			"Relay.Request",
		),
		(
			"HTTPProxy",
			"Transport",
			"HandRolled",
			"StockTSNode",
			"Wind",
			"upstream-typescript-shim",
			"Relay.Request",
		),
		(
			"Logger",
			"Diagnostics",
			"Standard",
			"StockTSNode",
			"Mist",
			"upstream-typescript-shim",
			"Telemetry.RetryBase",
		),
		(
			"FileSystem",
			"Host",
			"Layer2",
			"RustHost",
			"Mountain",
			"rust-native-host-boundary",
			"Rpc.Request",
		),
		(
			"FindFiles",
			"Workbench",
			"Layer3",
			"StockTSNode",
			"Sky",
			"upstream-typescript-shim",
			"Rpc.Request",
		),
		(
			"FileWatcher",
			"Host",
			"Layer4",
			"StockTSNode",
			"Mountain",
			"upstream-typescript-shim",
			"Rpc.Request",
		),
	] {
		let Row = Row_Of(Name);

		assert_eq!(Row.Domain, Domain, "{Name} domain");

		assert_eq!(Row.TierDefault, Tier, "{Name} tier default");

		assert_eq!(Row.Host, Host, "{Name} host");

		assert_eq!(Row.Owner, Owner, "{Name} owner");

		assert_eq!(
			Row.OwnerCrate,
			format!("Library{Owner}"),
			"{Name} owner crate"
		);

		assert_eq!(Row.Strategy, Strategy_Key, "{Name} strategy");

		assert_eq!(
			Row.OperationClass, Operation_Class,
			"{Name} operation class"
		);

		assert_eq!(
			Row.FollowUp.starts_with("Rust-eligible:"),
			Host == "RustHost",
			"{Name} follow-up reflects the host"
		);

		if Host == "RustHost" {
			assert!(
				Service::Is_Rust_Owner(Row.Owner),
				"{Name} RustHost capability must name a Rust owner"
			);

			assert_ne!(
				Row.Owner, "Wind",
				"{Name} must not name a TS shim as Rust host"
			);
		}
	}

	assert_eq!(
		Service::Surface_Kind_Of(
			"RemoteProcedureCall",
			"Transport",
			"gRPC",
			Strategy::RustNativeHostBoundary,
		),
		Common::Surface::Kind::Enum::ExternalProtocol
	);

	assert_eq!(
		Service::Surface_Kind_Of(
			"HTTPProxy",
			"Transport",
			"HandRolled",
			Strategy::UpstreamTypeScriptShim,
		),
		Common::Surface::Kind::Enum::HostBoundaryIPC
	);

	assert_eq!(
		Service::Surface_Kind_Of(
			"FileSystem",
			"Host",
			"Layer2",
			Strategy::RustNativeHostBoundary,
		),
		Common::Surface::Kind::Enum::WorkbenchService
	);

	assert_eq!(
		Service::Pattern_Of(
			"RemoteProcedureCall",
			"Transport",
			"gRPC",
			Strategy::RustNativeHostBoundary,
		),
		Common::Surface::Pattern::Enum::RequestResponse
	);

	assert_eq!(
		Service::Pattern_Of(
			"HTTPProxy",
			"Transport",
			"HandRolled",
			Strategy::UpstreamTypeScriptShim,
		),
		Common::Surface::Pattern::Enum::Command
	);

	assert_eq!(
		Service::Pattern_Of(
			"Logger",
			"Diagnostics",
			"Standard",
			Strategy::UpstreamTypeScriptShim,
		),
		Common::Surface::Pattern::Enum::Notification
	);

	// Negative controls: a Rust host boundary never resolves to the Wind shim,
	// while a stock transport shim resolves to Wind and an external tier to
	// External.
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

#[test]
fn Route_Policy_Classifies_Restored_Capabilities_And_Tasks_Host() {
	let Restored = [
		"Configuration",
		"Diagnostics",
		"Clipboard",
		"OpenExternal",
		"DocumentMirror",
		"ExtensionActivation",
		"ExtensionScan",
		"ModuleCache",
		"Telemetry",
		"IPC",
		"Terminal",
		"SCM",
		"Debug",
		"LanguageFeatures",
		"Search",
		"OutputChannel",
		"NativeHost",
		"TreeView",
		"Storage",
		"Model",
		"Tasks",
		"Auth",
		"Encryption",
	];

	for Name in Restored {
		let Capability = Registry::Capability::Find::Fn(Name)
			.unwrap_or_else(|| panic!("missing restored capability `{Name}`"));

		for Value in Capability.Values.iter().copied() {
			let (Host, Owner) = super::RoutePolicy::Host_Owner(
				"Tauri",
				"Desktop",
				"CocoonInProcess",
				"TauriIPC",
				Name,
				Value,
			)
			.unwrap_or_else(|Why| panic!("{Name}={Value}: {Why}"));

			let Expected_Host =
				super::ServicePlan::Host_For_Value(Value, Capability.Strategy);

			assert_eq!(Host, Expected_Host, "{Name}={Value} host");

			assert_eq!(
				Owner,
				super::ServicePlan::Owner_For_Value(
					Capability.Domain,
					Value,
					Expected_Host,
				),
				"{Name}={Value} owner"
			);

			let (Rest_Host, Rest_Owner) = super::RoutePolicy::Host_Owner(
				"Browser",
				"Desktop",
				"None",
				"None",
				Name,
				Value,
			)
			.unwrap_or_else(|Why| panic!("{Name}={Value} rest route: {Why}"));

			assert_eq!(
				(Rest_Host, Rest_Owner),
				("StockTSNode", "Upstream"),
				"{Name}={Value} rest route keeps the stock upstream fallback"
			);
		}
	}

	for Capability in Registry::Capability::Capabilities::Fn() {
		for Value in Capability.Values.iter().copied() {
			super::RoutePolicy::Host_Owner(
				"Tauri",
				"Desktop",
				"CocoonInProcess",
				"TauriIPC",
				Capability.Name,
				Value,
			)
			.unwrap_or_else(|Why| {
				panic!("{}={Value}: {Why}", Capability.Name)
			});
		}
	}

	assert_eq!(
		super::RoutePolicy::Host_Owner(
			"Tauri",
			"Desktop",
			"CocoonInProcess",
			"TauriIPC",
			"FileSystem",
			"Node",
		)
		.expect("FileSystem=Node host/owner"),
		("RustHost", "Mountain")
	);

	assert_eq!(
		super::RoutePolicy::Host_Owner(
			"Tauri",
			"Desktop",
			"CocoonInProcess",
			"TauriIPC",
			"Tasks",
			"Node",
		)
		.expect("Tasks=Node host/owner"),
		("ExternalService", "External")
	);
}

#[test]
fn Descriptor_Dispatch_High_Frequency_Custom_And_Signature_Metadata_Agree() {
	assert_eq!(
		Common::IPC::Descriptor::Table::Dispatch_Gates().len(),
		11,
		"one Descriptor DispatchGate row per FamilyRoutesToNode prefix gate"
	);

	let High_Frequency = Common::IPC::Descriptor::Table::High_Frequency_Wires();

	assert_eq!(High_Frequency.len(), 10, "runtime-only high-frequency metadata rows");

	assert!(
		High_Frequency
			.iter()
			.all(|Wire| Common::IPC::Descriptor::Table::Is_High_Frequency_Wire(Wire)),
		"every HighFrequencyWire metadata row answers the high-frequency predicate"
	);

	assert!(
		Common::IPC::Descriptor::Table::Is_High_Frequency_Wire("file:readFile"),
		"a HighFrequency Channel row answers the high-frequency predicate"
	);

	assert!(
		!Common::IPC::Descriptor::Table::Is_High_Frequency_Wire("file:cloneFile"),
		"a non-high-frequency wire does not answer the high-frequency predicate"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Custom_Target("storage:compareAndSwap"),
		Some("MountainIPCInvoke::Custom::StorageCompare_And_Swap"),
		"the storage compare-and-swap custom body has a typed Descriptor target"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Custom_Target("sky:editor:selectionChanged"),
		Some("MountainIPCInvoke::Custom::sky_editor_selectionChanged"),
		"the literal sky editor wire custom body has a typed Descriptor target"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Custom_Target("file:readFile"),
		None,
		"a handler-export wire has no custom target"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Custom_Targets().len(),
		24,
		"one CustomTarget row per custom dispatch body without a handler export"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Custom_Target_Call("storage:compareAndSwap"),
		Some(("RunTime", "Arguments")),
		"the storage compare-and-swap custom body carries its context/arguments shape"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Custom_Target_Call("sky:editor:visibleChanged"),
		Some(("None", "Arguments")),
		"a background-sky custom body carries its context/arguments shape"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Custom_Target_Call("file:readFile"),
		None,
		"a handler-export wire has no custom call shape"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Handler_Signatures().len(),
		187,
		"one HandlerSignature row per MountainHandler wire"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Handler_Signature_Of("commands:execute"),
		Some((
			"Dispatch::Commands::Execute::Fn",
			"Async",
			"RunTime: Arc<ApplicationRunTime>",
			"Arguments: Vec<Value>"
		)),
		"a MountainHandler wire carries its export target, asyncness, context and arguments"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Handler_Signature_Of("file:read")
			.map(|(_, Asyncness, _, _)| Asyncness),
		Some("Async"),
		"a remapped Native handler wire carries its export signature"
	);

	assert_eq!(
		Common::IPC::Descriptor::Table::Handler_Signature_Of("not:a:wire"),
		None,
		"an undeclared wire has no handler signature"
	);
}

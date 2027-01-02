//! # FeatureCore::Validate: invariants and gaps of the unified feature core
//!
//! ## Contract
//!
//! - `Fn(Features, Capabilities, Profiles, Manifests)` evaluates every
//!   invariant over the registry, the owning Cargo manifests and every profile
//!   snapshot: unique IDs, resolvable requirements, non-empty non-reactor and
//!   reactor implementations, registry/manifest parity, ReactorBackend umbrella
//!   membership, upstream-shim default strategy, 96-profile coverage (base +
//!   `-reactor`), non-reactor/reactor parity, resolved capabilities,
//!   tier-feature mapping, conformance hooks and capability references (unknown
//!   capabilities or values are rejected).
//! - `Check(Root)`: derive the core and return every failing invariant as a
//!   problem string, then append the `Tier_Agreement(Root)` findings for the
//!   Mountain tier resolver, the `MountainIPCInvoke` tier gates and the Hosted
//!   environment-registry Tier rows, followed by `CapabilityPolicy::Problems`
//!   for the typed host/owner/route/tier requirement table (used by the
//!   `FeatureCoreCheck` gate row).
//! - `MUST` collect every finding before returning; nothing is short-circuited.
//!
//! ## Limits
//!
//! - Pure over the registry rows, manifests and snapshots; no file reads in
//!   `Fn`.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::FeatureCore::{
	Model::{
		CapabilityRow,
		FeatureRow,
		FeatureSnapshot,
		GapRow,
		InvariantRow,
		Policy,
		Strategy,
		TierGate,
	},
	Registry,
};

fn Checked(ID: &str, Problems: Vec<String>, Ok_Detail: String) -> InvariantRow {
	InvariantRow {
		ID: ID.to_string(),

		Ok: Problems.is_empty(),

		Detail: match Problems.is_empty() {
			true => Ok_Detail,

			false => Problems.join("; "),
		},
	}
}

/// Evaluate every invariant and gap of the unified feature core.
pub fn Fn(
	Features: &[FeatureRow],

	Capabilities: &[CapabilityRow],

	Profiles: &[FeatureSnapshot],

	Manifests: &BBTreeMap<String, Vec<String>>,
) -> (Vec<InvariantRow>, Vec<GapRow>) {
	let mut Invariants: Vec<InvariantRow> = Vec::new();

	let mut Gaps: Vec<GapRow> = Vec::new();

	let Feature_IDs: BBTreeSet<&str> =
		Features.iter().map(|Each| Each.ID).collect();

	let Capability_Names: BBTreeSet<&str> =
		Capabilities.iter().map(|Each| Each.Name).collect();

	// 1. Unique, non-empty IDs per owning crate. A Cargo feature name is scoped
	//    to its crate, so `MistDNS` (Mountain + Air) and `TestStage` (Rest +
	//    Maintain) are distinct rows keyed `Owner::ID`; within one owner an ID
	//    is unique.
	let mut Problems: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<(&str, &str)> = BBTreeSet::new();

	for Row in Features {
		if Row.ID.is_empty() {
			Problems.push(String::from("feature with empty ID"));
		}

		if !Seen.insert((Row.Owner, Row.ID)) {
			Problems.push(format!(
				"duplicate feature ID `{}` in owner `{}`",
				Row.ID, Row.Owner
			));
		}

		if Row.Owner.is_empty() || Row.Domain.is_empty() {
			Problems.push(format!(
				"feature `{}` has an empty owner or domain",
				Row.ID
			));
		}
	}

	let mut Seen_Capabilities: BBTreeSet<&str> = BBTreeSet::new();

	for Row in Capabilities {
		if Row.Name.is_empty() {
			Problems.push(String::from("capability with empty name"));
		}

		if !Seen_Capabilities.insert(Row.Name) {
			Problems.push(format!("duplicate capability `{}`", Row.Name));
		}
	}

	Invariants.push(Checked(
		"unique-ids",

		Problems,

		format!(
			"{} feature rows have unique (Owner, ID) keys (Cargo names are crate-scoped; duplicates across owners are keyed Owner::ID) and {} capability rows have unique names",

			Features.len(),

			Capabilities.len()
		),
	));

	// 2. Every requirement resolves to a known feature or capability.
	let mut Problems: Vec<String> = Vec::new();

	for Row in Features {
		for Requirement in Row.Requires {
			if !Feature_IDs.contains(*Requirement)
				&& !Requirement.starts_with("Tier.")
			{
				Problems.push(format!(
					"{}: requirement `{Requirement}` names no registered feature",
					Row.ID
				));
			}
		}
	}

	Invariants.push(Checked(
		"requires-resolve",
		Problems,
		"every feature requirement names a registered feature".to_string(),
	));

	// 2b. Unknown capabilities are rejected: every `Tier.<Name>` requirement,
	//     every `Capability=Value` tier requirement, every tier-feature row and
	//     every snapshot capability key must name a declared capability, and
	//     every required/resolved value must be one of its allowed values.
	let mut Problems: Vec<String> = Vec::new();

	for Row in Features {
		for Requirement in Row.Requires {
			if let Some(Name) = Requirement.strip_prefix("Tier.") {
				if !Capability_Names.contains(Name) {
					Problems.push(format!(
						"{}: requirement `{Requirement}` names no registered capability",
						Row.ID
					));
				}
			}
		}

		for Requirement in Row.Tiers {
			match Requirement.split_once('=') {
				Some((Name, Value)) => {
					match Capabilities.iter().find(|Each| Each.Name == Name) {
						Some(Capability) => {
							if !Capability.Values.contains(&Value) {
								Problems.push(format!(
									"{}: tier requirement `{Requirement}` names no allowed value of `{Name}`",

									Row.ID
								));
							}
						},

						None => {
							Problems.push(format!(
								"{}: tier requirement `{Requirement}` names no registered capability",
								Row.ID
							))
						},
					}
				},

				None => {
					Problems.push(format!(
						"{}: tier requirement `{Requirement}` is not Capability=Value",
						Row.ID
					))
				},
			}
		}
	}

	for Row in Registry::Tier::Feature_Rows::Fn() {
		match Row.Key.strip_prefix("Tier") {
			Some(Name) => {
				match Capabilities.iter().find(|Each| Each.Name == Name) {
					Some(Capability) => {
						if !Capability.Values.contains(&Row.Value) {
							Problems.push(format!(
								"tier-feature row `{}={}` is not an allowed value of `{Name}`",
								Row.Key, Row.Value
							));
						}
					},

					None => {
						Problems.push(format!(
							"tier-feature row key `{}` names no registered capability",
							Row.Key
						))
					},
				}
			},

			None => {
				Problems.push(format!(
					"tier-feature row key `{}` is not a Tier<Capability> key",
					Row.Key
				))
			},
		}
	}

	for Snapshot in Profiles {
		for (Name, Value) in &Snapshot.Capabilities {
			match Capabilities.iter().find(|Each| Each.Name == Name.as_str()) {
				Some(Capability) => {
					if !Capability.Values.contains(&Value.as_str()) {
						Problems.push(format!(
							"{}: capability {Name}={Value} is not an allowed value",
							Snapshot.Profile
						));
					}
				},

				None => {
					Problems.push(format!(
						"{}: capability `{Name}` is not a registered capability",
						Snapshot.Profile
					))
				},
			}
		}
	}

	Invariants.push(Checked(
		"capabilities-known",

		Problems,

		format!(
			"every capability reference resolves to one of {} declared capabilities and an allowed value",

			Capabilities.len()
		),
	));

	// 3. Every row carries non-empty non-reactor and reactor implementations
	//    and a summary; every capability default is one of its values.
	let mut Problems: Vec<String> = Vec::new();

	for Row in Features {
		if Row.NonReactor.trim().is_empty() {
			Problems
				.push(format!("{}: empty non-reactor implementation", Row.ID));
		}

		if Row.Reactor.trim().is_empty() {
			Problems.push(format!("{}: empty reactor implementation", Row.ID));
		}

		if Row.Summary.trim().is_empty() {
			Problems.push(format!("{}: empty summary", Row.ID));
		}
	}

	for Row in Capabilities {
		if Row.NonReactor.trim().is_empty() {
			Problems.push(format!(
				"{}: empty non-reactor implementation",
				Row.Name
			));
		}

		if Row.Reactor.trim().is_empty() {
			Problems
				.push(format!("{}: empty reactor implementation", Row.Name));
		}

		if !Row.Values.contains(&Row.Default) {
			Problems.push(format!(
				"{}: default `{}` is not one of its values",
				Row.Name, Row.Default
			));
		}
	}

	Invariants.push(Checked(
		"implementations-present",

		Problems,

		"every feature and capability has non-reactor and reactor implementations and a valid default"
			.to_string(),
	));

	// 4. Registry/manifest parity: every registry row is declared in its owning
	//    crate's [features] table and every declared feature is in the
	//    registry.
	let mut Problems: Vec<String> = Vec::new();

	for (Owner, Relative) in Registry::Manifest::Owners::Const {
		let Declared: &Vec<String> = match Manifests.get(*Owner) {
			Some(Declared) => Declared,

			None => {
				Problems
					.push(format!("{Owner}: manifest {Relative} was not read"));

				continue;
			},
		};

		for Row in Features.iter().filter(|Each| Each.Owner == *Owner) {
			if !Declared.iter().any(|Each| Each.as_str() == Row.ID) {
				Problems.push(format!(
					"{Owner}: registry feature `{}` is not declared in {Relative}",
					Row.ID
				));
			}
		}

		for Declared_Feature in Declared {
			if !Features.iter().any(|Each| {
				Each.Owner == *Owner && Each.ID == Declared_Feature.as_str()
			}) {
				Problems.push(format!(
					"{Owner}: {Relative} declares `{Declared_Feature}` but the registry does not"
				));
			}
		}
	}

	Invariants.push(Checked(
		"declared-features",
		Problems,
		format!(
			"{} owning manifests match the registry feature-for-feature",
			Registry::Manifest::Owners::Const.len()
		),
	));

	// 5. ReactorBackend umbrella membership is owned by the registry and agrees
	//    with the Reactor* rows.
	let mut Problems: Vec<String> = Vec::new();

	match Registry::Feature::Find::Fn("ReactorBackend") {
		Some(Umbrella) => {
			if Umbrella.Policy != Policy::ReactorUmbrella {
				Problems.push(String::from(
					"ReactorBackend must have Policy::ReactorUmbrella",
				));
			}

			if Umbrella.Requires != Registry::Reactor::Umbrella_Members::Const {
				Problems.push(String::from(
					"ReactorBackend.Requires must equal Registry::Reactor::Umbrella_Members::Const",
				));
			}
		},

		None => {
			Problems.push(String::from(
				"registry has no ReactorBackend umbrella row",
			))
		},
	}

	for Member in Registry::Reactor::Umbrella_Members::Const {
		match Registry::Feature::Find::Fn(Member) {
			Some(Row) => {
				if Row.Owner != "Mountain"
					|| !matches!(
						Row.Policy,
						Policy::Reactor | Policy::BuildOnly
					) {
					Problems.push(format!(
						"umbrella member `{Member}` must be a Mountain Reactor*/BuildOnly row"
					));
				}
			},

			None => {
				Problems.push(format!(
					"umbrella member `{Member}` is not a registered feature"
				))
			},
		}

		if Registry::Reactor::Not_Umbrella::Const.contains(Member) {
			Problems.push(format!(
				"`{Member}` is both an umbrella member and not-yet-umbrella"
			));
		}
	}

	for Row in Features.iter().filter(|Each| {
		Each.Owner == "Mountain" && Each.Policy == Policy::Reactor
	}) {
		if !Registry::Reactor::Umbrella_Members::Const.contains(&Row.ID)
			&& !Registry::Reactor::Not_Umbrella::Const.contains(&Row.ID)
		{
			Problems.push(format!(
				"{}: Reactor* slice is neither an umbrella member nor a documented not-yet member",

				Row.ID
			));
		}
	}

	for Name in Registry::Reactor::Not_Umbrella::Const {
		match Registry::Feature::Find::Fn(Name) {
			Some(Row) => {
				if Row.Policy != Policy::Reactor {
					Problems.push(format!(
						"not-yet-umbrella `{Name}` must have Policy::Reactor"
					));
				}
			},

			None => {
				Problems.push(format!(
					"not-yet-umbrella `{Name}` is not a registered feature"
				))
			},
		}
	}

	Invariants.push(Checked(
		"reactor-umbrella",

		Problems,

		format!(
			"ReactorBackend composes {} members; {} documented slices stay outside until their tests pass",

			Registry::Reactor::Umbrella_Members::Const.len(),

			Registry::Reactor::Not_Umbrella::Const.len()
		),
	));

	// 6. Upstream TypeScript shim is the default strategy; every Rust-native
	//    row is explicitly documented.
	let mut Problems: Vec<String> = Vec::new();

	if Strategy::DEFAULT != Strategy::UpstreamTypeScriptShim {
		Problems.push(String::from(
			"Strategy::DEFAULT must be UpstreamTypeScriptShim",
		));
	}

	for Row in Features {
		if Row.Strategy.Is_Native()
			&& (Row.Summary.trim().is_empty()
				|| !Row.Reactor.to_ascii_lowercase().contains("rust-native")
					&& !Row.Reactor.to_ascii_lowercase().contains("reactor")
					&& !Row.Reactor.contains("Reactor"))
		{
			Problems.push(format!(
				"{}: Rust-native strategy needs a documented host-boundary/reactor implementation",

				Row.ID
			));
		}
	}

	for Row in Capabilities {
		if Row.Strategy.Is_Native()
			&& (Row.Summary.trim().is_empty() || Row.Reactor.trim().is_empty())
		{
			Problems.push(format!(
				"{}: Rust-native capability needs a documented implementation",
				Row.Name
			));
		}
	}

	let Upstream: usize = Features
		.iter()
		.filter(|Each| Each.Strategy == Strategy::UpstreamTypeScriptShim)
		.count()
		+ Capabilities
			.iter()
			.filter(|Each| Each.Strategy == Strategy::UpstreamTypeScriptShim)
			.count();

	let Native: usize = Features
		.iter()
		.filter(|Each| Each.Strategy.Is_Native())
		.count()
		+ Capabilities.iter().filter(|Each| Each.Strategy.Is_Native()).count();

	if Upstream == 0 {
		Problems.push(String::from(
			"no row uses the default UpstreamTypeScriptShim strategy",
		));
	}

	Invariants.push(Checked(
		"upstream-shim-default",

		Problems,

		format!(
			"upstream TypeScript shim is the default strategy ({Upstream} rows); {Native} Rust-native rows are host-boundary/build/performance only"
		),
	));

	// 6b. Capability strategy and tier default agree: a capability routed to
	//     Mountain by default is Rust-native at the host boundary, a capability
	//     routed to Node by default is the upstream TypeScript shim (or another
	//     non-native strategy); a NodeDeferred default or any exception needs
	// an     explicit typed TierRationale. TierGate and the MountainIPCInvoke
	// gate     agreement are checked by Tier_Agreement(Root).
	let mut Problems: Vec<String> = Vec::new();

	let mut Mountain_Native: usize = 0;

	let mut Node_Upstream: usize = 0;

	let mut Rationales: usize = 0;

	for Row in Capabilities {
		if !Row.TierRationale.trim().is_empty() {
			Rationales += 1;
		}

		match Row.Default {
			"Mountain" => {
				if Row.Strategy.Is_Native() {
					Mountain_Native += 1;
				} else if Row.TierRationale.trim().is_empty() {
					Problems.push(format!(
						"{}: default Mountain requires a Rust-native strategy (found {}) or an explicit TierRationale",

						Row.Name,

						Row.Strategy.Key()
					));
				}
			},

			"Node" => {
				if !Row.Strategy.Is_Native() {
					Node_Upstream += 1;
				} else if Row.TierRationale.trim().is_empty() {
					Problems.push(format!(
						"{}: default Node requires a non-native strategy (found {}) or an explicit TierRationale",

						Row.Name,

						Row.Strategy.Key()
					));
				}
			},

			"NodeDeferred" => {
				if Row.TierRationale.trim().is_empty() {
					Problems.push(format!(
						"{}: NodeDeferred default requires an explicit TierRationale",
						Row.Name
					));
				}
			},

			_ => {},
		}
	}

	Invariants.push(Checked(
		"capability-strategy-tier-alignment",

		Problems,

		format!(
			"{Mountain_Native} Mountain-default capabilities are Rust-native at the host boundary, {Node_Upstream} Node-default capabilities use the upstream TypeScript shim, and {Rationales} row(s) carry an explicit tier rationale"
		),
	));

	// 7. Every generated profile is covered: base and `-reactor` variation for
	//    every base, and every snapshot resolves every registry row.
	let mut Problems: Vec<String> = Vec::new();

	let Names: BBTreeSet<&str> =
		Profiles.iter().map(|Each| Each.Profile.as_str()).collect();

	for Snapshot in Profiles {
		if !Names.contains(Snapshot.Base.as_str()) {
			Problems.push(format!(
				"{}: base profile `{}` has no snapshot",
				Snapshot.Profile, Snapshot.Base
			));
		}

		if !Names.contains(format!("{}-reactor", Snapshot.Base).as_str()) {
			Problems.push(format!(
				"{}: base `{}` has no -reactor snapshot",
				Snapshot.Profile, Snapshot.Base
			));
		}

		if Snapshot.Features.len() != Features.len() {
			Problems.push(format!(
				"{}: {} feature rows resolved, expected {}",
				Snapshot.Profile,
				Snapshot.Features.len(),
				Features.len()
			));
		}

		for Feature in &Snapshot.Features {
			if !Features.iter().any(|Each| {
				Each.ID == Feature.ID.as_str()
					&& Each.Owner == Feature.Owner.as_str()
			}) {
				Problems.push(format!(
					"{}: snapshot row `{}` ({}) is not in the registry",
					Snapshot.Profile, Feature.ID, Feature.Owner
				));
			}

			if Feature.Enabled && !Feature.Reachable {
				Problems.push(format!(
					"{}: enabled feature `{}` is not reachable",
					Snapshot.Profile, Feature.ID
				));
			}
		}

		for Cargo_Feature in &Snapshot.CargoFeatures {
			if !Features.iter().any(|Each| Each.ID == Cargo_Feature.as_str()) {
				Problems.push(format!(
					"{}: Cargo feature `{Cargo_Feature}` is not in the registry",
					Snapshot.Profile
				));
			}
		}
	}

	if Profiles.is_empty() {
		Problems.push(String::from("no profile snapshots resolved"));
	}

	Invariants.push(Checked(
		"profiles-complete",

		Problems,

		format!(
			"{} profiles resolve every registry row; every base has its -reactor variation",

			Profiles.len()
		),
	));

	// 8. Non-reactor/reactor parity: reactor profiles select ReactorBackend and
	//    reactor slices; base profiles never select a Reactor* feature.
	let mut Problems: Vec<String> = Vec::new();

	for Snapshot in Profiles {
		if Snapshot.Reactor
			&& !Snapshot
				.CargoFeatures
				.iter()
				.any(|Each| Each.as_str() == "ReactorBackend")
		{
			Problems.push(format!(
				"{}: -reactor profile does not select ReactorBackend",
				Snapshot.Profile
			));
		}

		if !Snapshot.Reactor {
			for Feature in &Snapshot.CargoFeatures {
				if Feature.starts_with("Reactor")
					|| Feature == "RestReactorBuild"
				{
					Problems.push(format!(
						"{}: base profile selects reactor feature `{Feature}`",
						Snapshot.Profile
					));
				}
			}
		}

		for Row in &Snapshot.Features {
			if !Row.Enabled {
				continue;
			}

			if let Some(Def) = Registry::Feature::Find::Fn(&Row.ID) {
				let Reactor_Row = matches!(
					Def.Policy,
					Policy::Reactor | Policy::ReactorUmbrella
				) || Def.Domain == "Reactor";

				if Reactor_Row && !Snapshot.Reactor {
					Problems.push(format!(
						"{}: base profile enables reactor row `{}`",
						Snapshot.Profile, Row.ID
					));
				}

				if Reactor_Row && Row.Availability.Key() != "Reactor" {
					Problems.push(format!(
						"{}: enabled reactor row `{}` has availability {}",
						Snapshot.Profile,
						Row.ID,
						Row.Availability.Key()
					));
				}

				if !Reactor_Row && Row.Availability.Key() == "Reactor" {
					Problems.push(format!(
						"{}: non-reactor row `{}` resolved as Reactor",
						Snapshot.Profile, Row.ID
					));
				}
			}
		}
	}

	Invariants.push(Checked(
		"reactor-parity",

		Problems,

		"reactor profiles select ReactorBackend and reactor slices; base profiles never select a Reactor* feature"
			.to_string(),
	));

	// 9. Every capability resolves in every snapshot to an allowed value.
	let mut Problems: Vec<String> = Vec::new();

	for Snapshot in Profiles {
		for Capability in Capabilities {
			match Snapshot.Capabilities.get(Capability.Name) {
				Some(Value) => {
					if !Capability
						.Values
						.iter()
						.any(|Each| *Each == Value.as_str())
					{
						Problems.push(format!(
							"{}: {}={Value} not in [{}]",
							Snapshot.Profile,
							Capability.Name,
							Capability.Values.join(",")
						));
					}
				},

				None => {
					Problems.push(format!(
						"{}: capability {} unresolved",
						Snapshot.Profile, Capability.Name
					))
				},
			}
		}
	}

	Invariants.push(Checked(
		"capabilities-resolved",
		Problems,
		format!(
			"every profile resolves all {} capabilities to an allowed value",
			Capabilities.len()
		),
	));

	// 10. Tier/flag-derived Cargo features are registered and keyed by a
	//     declared capability.
	let mut Problems: Vec<String> = Vec::new();

	for Row in Registry::Tier::Feature_Rows::Fn() {
		if !Features
			.iter()
			.any(|Each| Each.Owner == "Mountain" && Each.ID == Row.Feature)
		{
			Problems.push(format!(
				"derived feature `{}` is not a registered Mountain feature",
				Row.Feature
			));
		}

		match Row.Key.strip_prefix("Tier") {
			Some(Name) => {
				if !Capability_Names.contains(Name) {
					Problems.push(format!(
						"derived row key `{}` names no registered capability",
						Row.Key
					));
				}
			},

			None => {
				Problems.push(format!(
					"derived row key `{}` is not a Tier<Capability> key",
					Row.Key
				))
			},
		}
	}

	Invariants.push(Checked(
		"tier-features-declared",

		Problems,

		"every tier/flag-derived Cargo feature is registered and keyed by a declared capability"
			.to_string(),
	));

	// 11. Conformance hooks: every row declares at least one hook and every
	//     snapshot carries one hook per enabled feature.
	let mut Problems: Vec<String> = Vec::new();

	for Row in Features {
		if Row.TestHooks.is_empty() {
			Problems.push(format!("{}: no conformance/test hook", Row.ID));
		}
	}

	for Row in Capabilities {
		if Row.TestHooks.is_empty() {
			Problems.push(format!("{}: no conformance/test hook", Row.Name));
		}
	}

	for Snapshot in Profiles {
		let Enabled: usize =
			Snapshot.Features.iter().filter(|Each| Each.Enabled).count();

		if Snapshot.Conformance.len() != Enabled {
			Problems.push(format!(
				"{}: {} conformance hooks for {Enabled} enabled features",
				Snapshot.Profile,
				Snapshot.Conformance.len()
			));
		}
	}

	Invariants.push(Checked(
		"conformance-hooks",

		Problems,

		"every registry row declares a conformance/test hook and every snapshot carries one hook per enabled feature"
			.to_string(),
	));

	// 12. Report order: the diagnostics presentation order names every Mountain
	//     feature exactly once (DebugREPL-first wire order preserved).
	let mut Problems: Vec<String> = Vec::new();

	let mut Seen_Report: BBTreeSet<&str> = BBTreeSet::new();

	for Name in Registry::Report::Order::Const {
		if !Seen_Report.insert(*Name) {
			Problems.push(format!("duplicate report-order name `{Name}`"));
		}

		if !Features
			.iter()
			.any(|Each| Each.Owner == "Mountain" && Each.ID == *Name)
		{
			Problems.push(format!(
				"report-order name `{Name}` is not a registered Mountain feature"
			));
		}
	}

	for Row in Features.iter().filter(|Each| Each.Owner == "Mountain") {
		if !Seen_Report.contains(Row.ID) {
			Problems.push(format!(
				"{}: Mountain feature missing from the report order",
				Row.ID
			));
		}
	}

	Invariants.push(Checked(
		"report-order-complete",
		Problems,
		format!(
			"the diagnostics report order names all {} Mountain features exactly once",
			Features.iter().filter(|Each| Each.Owner == "Mountain").count()
		),
	));

	// --- Non-fatal gaps -----------------------------------------------------

	let Opt_In: Vec<String> = Features
		.iter()
		.filter(|Each| {
			Each.Policy == Policy::OptIn
				&& !Profiles.iter().any(|Profile| {
					Profile.Features.iter().any(|Row| {
						Row.Enabled
							&& Row.ID.as_str() == Each.ID
							&& Row.Owner.as_str() == Each.Owner
					})
				})
		})
		.map(|Each| format!("{}::{}", Each.Owner, Each.ID))
		.collect();

	if !Opt_In.is_empty() {
		Gaps.push(GapRow {
			ID: "opt-in-features-unselected".to_string(),
			Detail: format!(
				"{} opt-in feature(s) are compiled only when an explicit \
				 `--features`/CargoFeatures opt-in names them; no generated \
				 profile selects them: {}",
				Opt_In.len(),
				Opt_In.join(", ")
			),
		});
	}

	if !Registry::Reactor::Not_Umbrella::Const.is_empty() {
		Gaps.push(GapRow {
			ID: "reactor-not-umbrella".to_string(),
			Detail: format!(
				"declared Reactor* slices intentionally outside ReactorBackend \
				 until their focused tests pass: {}",
				Registry::Reactor::Not_Umbrella::Const.join(", ")
			),
		});
	}

	Gaps.push(GapRow {
		ID: "native-strategies".to_string(),
		Detail: format!(
			"{Native} row(s) use a Rust-native strategy at the host boundary, \
			 build/control plane or performance path; {Upstream} rows default \
			 to the upstream TypeScript shim"
		),
	});

	(Invariants, Gaps)
}

/// Mountain IPC dispatcher rows relative to the Land root; their
/// `FamilyRoutesToNode`/`TierRoutesToNode` gates are the tier gates checked
/// against `TierGate::Routed`.
pub const Tier_Routing_Source: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke/DispatchRows.rs";

/// Tier resolver relative to the Land root; it must derive the fallback from
/// the generated FeatureCore capability default.
pub const Tier_Resolver_Source: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Tier/Routing/ResolveRouteTier.rs";

/// Hosted environment registry relative to the Land root; its `tier!` rows
/// carry a default copy that must agree with the capability default.
pub const Tier_Environment_Registry_Source: &str =
	"Substrate/Hosted/Source/Environment/Registry.rs";

/// Extract the capability names gated by `FamilyRoutesToNode("<prefix>")`
/// calls (mapped through the single authored
/// `Common::IPC::Channel::Route::Tier` prefix table) and legacy
/// `TierRoutesToNode("Tier<Name>")` calls. Comment lines are skipped; a
/// non-literal or unknown prefix is rejected. A capability may be gated at
/// several call sites; the agreement check deduplicates names.
pub fn Gated_Capabilities(Source: &str) -> Result<Vec<&str>, String> {
	let mut Out: Vec<&str> = Vec::new();

	for Line in Source.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with("//") {
			continue;
		}

		for Marker in ["FamilyRoutesToNode(", "TierRoutesToNode("] {
			let Some(At) = Trimmed.find(Marker) else {
				continue;
			};

			let Rest = Trimmed[At + Marker.len()..].trim_start();

			let Some(Quoted) = Rest.strip_prefix('"') else {
				return Err(format!(
					"{Marker} must pass a literal key: {Trimmed}"
				));
			};

			let Some(End) = Quoted.find('"') else {
				return Err(format!(
					"{Marker} has an unterminated key literal: {Trimmed}"
				));
			};

			let Key = &Quoted[..End];

			if Marker == "FamilyRoutesToNode(" {
				match Common::IPC::Channel::Route::Tier
					.iter()
					.find(|(Prefix, _)| *Prefix == Key)
				{
					Some((_, Capability)) => Out.push(*Capability),

					None => {
						return Err(format!(
							"FamilyRoutesToNode prefix `{Key}` is not a Route::Tier prefix"
						));
					},
				}
			} else {
				let Some(Name) = Key.strip_prefix("Tier") else {
					return Err(format!(
						"TierRoutesToNode gate key `{Key}` is not a Tier<Capability> key"
					));
				};

				Out.push(Name);
			}
		}
	}

	Ok(Out)
}

/// Extract the `tier!("Tier<Name>" | ReadTierName | "<Default>" | ...)` rows
/// of the Hosted environment registry.
pub fn Tier_Environment_Defaults(Source: &str) -> Vec<(String, String)> {
	let mut Out: Vec<(String, String)> = Vec::new();

	let mut Rest = Source;

	while let Some(At) = Rest.find("tier!(") {
		let Body = &Rest[At + "tier!(".len()..];

		let Some(End) = Body.find(')') else {
			break;
		};

		let Invocation = &Body[..End];

		let Quoted: Vec<&str> = Invocation
			.split('"')
			.enumerate()
			.filter_map(|(Index, Part)| (Index % 2 == 1).then_some(Part))
			.collect();

		if Quoted.len() >= 2 {
			let Key = Quoted[0];

			let Default = Quoted[1];

			if let Some(Name) = Key.strip_prefix("Tier") {
				Out.push((Name.to_string(), Default.to_string()));
			}
		}

		Rest = &Body[End + 1..];
	}

	Out
}

/// Check the tier gate, Hosted environment default and resolver agreement
/// against the capability rows. Pure over its inputs for unit tests.
pub fn Tier_Agreement_Problems(
	Capabilities: &[CapabilityRow],

	Gated: &[&str],

	Environment_Defaults: &[(String, String)],

	Resolver: &str,
) -> Vec<String> {
	let mut Problems: Vec<String> = Vec::new();

	let Routed: BBTreeSet<&str> = Capabilities
		.iter()
		.filter(|Each| Each.TierGate == TierGate::Routed)
		.map(|Each| Each.Name)
		.collect();

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Name in Gated {
		if !Seen.insert(*Name) {
			continue;
		}

		match Capabilities.iter().find(|Each| Each.Name == *Name) {
			Some(Row) => {
				if Row.TierGate != TierGate::Routed {
					Problems.push(format!(
						"tier gate names capability `{Name}` whose TierGate is {}",
						Row.TierGate.Key()
					));
				}

				if !Row.Values.contains(&"Node") {
					Problems.push(format!(
						"tier gate for `{Name}` routes to Node but Node is not an allowed value"
					));
				}
			},

			None => {
				Problems.push(format!(
					"tier gate names unknown capability `{Name}`"
				))
			},
		}
	}

	for Name in &Routed {
		if !Seen.contains(*Name) {
			Problems.push(format!(
				"capability `{Name}` is TierGate::Routed but MountainIPCInvoke has no TierRoutesToNode(\"Tier{Name}\") gate"
			));
		}
	}

	for (Name, Default) in Environment_Defaults {
		match Capabilities.iter().find(|Each| Each.Name == Name.as_str()) {
			Some(Row) => {
				if Row.Default != Default.as_str() {
					Problems.push(format!(
						"Hosted environment registry Tier{Name} default `{Default}` differs from FeatureCore default `{}`",

						Row.Default
					));
				}
			},

			None => {},
		}
	}

	for Row in Capabilities {
		if !Environment_Defaults
			.iter()
			.any(|(Name, _)| Name.as_str() == Row.Name)
		{
			Problems.push(format!(
				"Hosted environment registry has no Tier{} row for capability `{}`",
				Row.Name, Row.Name
			));
		}
	}

	if Resolver.contains("BakedConst") || Resolver.contains("option_env!") {
		Problems.push(String::from(
			"ResolveRouteTier must read the descriptor/FeatureCore policy, not a hand-authored BakedConst/option_env! baseline",
		));
	}

	for Required in ["ServicePlan", "TierGate", "Runtime::Capability::Resolve"]
	{
		if !Resolver.contains(Required) {
			Problems.push(format!(
				"ResolveRouteTier must read the descriptor/FeatureCore policy ({Required} missing)"
			));
		}
	}

	Problems
}

/// Read the Mountain tier routing/resolver and Hosted environment registry
/// sources and return every disagreement with the capability rows.
///
/// # Errors
///
/// Returns a message naming the source when it cannot be read or a gate call
/// is not a literal `Tier<Capability>` key.
pub fn Tier_Agreement(Root: &std::path::Path) -> Result<Vec<String>, String> {
	let Read = |Relative: &str| -> Result<String, String> {
		Hosted::Scan::File::Text(&Root.join(Relative))
			.map(|Text| Text.as_ref().to_string())
			.map_err(|Cause| format!("{Relative}: {Cause}"))
	};

	let Routing = Read(Tier_Routing_Source)?;

	let Resolver = Read(Tier_Resolver_Source)?;

	let Environment = Read(Tier_Environment_Registry_Source)?;

	let Gated = Gated_Capabilities(&Routing)?;

	let Environment_Defaults = Tier_Environment_Defaults(&Environment);

	Ok(Tier_Agreement_Problems(
		Registry::Capability::Capabilities::Fn(),
		&Gated,
		&Environment_Defaults,
		&Resolver,
	))
}

/// Derive the core and return every failing invariant as a problem string,
/// followed by the tier gate/resolver/environment agreement findings and the
/// typed capability policy table validation problems.
///
/// # Errors
///
/// Returns a message when the core cannot be derived or a tier source cannot
/// be read.
pub fn Check(Root: &std::path::Path) -> Result<Vec<String>, String> {
	let Core = super::Derive::Fn(Root)?;

	let mut Problems: Vec<String> = Core
		.Invariants
		.iter()
		.filter(|Each| !Each.Ok)
		.map(|Each| format!("{}: {}", Each.ID, Each.Detail))
		.collect();

	for Each in Tier_Agreement(Root)? {
		Problems.push(format!("capability-tier-gate: {Each}"));
	}

	for Each in
		::FeatureCore::CapabilityPolicy::Problems(Registry::Capability::Capabilities::Fn())
	{
		Problems.push(Each);
	}

	Ok(Problems)
}

//! # FeatureMatrix::Validate: gate and knowledge invariants of the thin view
//!
//! ## Contract
//!
//! - `Fn(Core, Features, Manifest, Knowledge)`: evaluates the gate and fact
//!   invariants over the canonical `FeatureCore::Model::Core` view: declared
//!   feature gates, route gates, composition/build gates, Mountain feature
//!   table, profile descriptors, capability values, tier/derived features and
//!   fact-table consistency. Identity, dependency closure, profile coverage and
//!   capability resolution stay owned by `FeatureCore::Validate` and the
//!   `graph-complete` invariant.
//! - `MUST` collect every finding before returning; nothing is short-circuited.
//!
//! ## Limits
//!
//! - Pure over the view rows and typed core; no file reads.

use ::FeatureMatrix::{Cargo::Manifest, Facts::Knowledge};

use super::Matrix::{FeatureGateRow, GapRow, InvariantRow};

/// Evaluate the invariants and gaps of one derived view.
pub fn Fn(
	Core: &::FeatureCore::Model::Core,

	Features: &[FeatureGateRow],

	Manifest: &Manifest,

	Knowledge: &Knowledge,
) -> (Vec<InvariantRow>, Vec<GapRow>) {
	let mut Invariants: Vec<InvariantRow> = Vec::new();

	let mut Gaps: Vec<GapRow> = Vec::new();

	let Check =
		|ID: &str, Problems: Vec<String>, Ok_Detail: String| -> InvariantRow {
			InvariantRow {
				ID: ID.to_string(),

				Ok: Problems.is_empty(),

				Detail: match Problems.is_empty() {
					true => Ok_Detail,

					false => Problems.join("; "),
				},
			}
		};

	// 1. The canonical core resolved every generated profile.
	let mut Problems: Vec<String> = Vec::new();

	if Core.Profiles.len() != Core.Counts.Profiles {
		Problems.push(format!(
			"{} profile snapshots for {} counted profiles",
			Core.Profiles.len(),
			Core.Counts.Profiles
		));
	}

	if Core.Profiles.is_empty() {
		Problems.push(String::from("no profile snapshots resolved"));
	}

	Invariants.push(Check(
		"profiles-resolved",
		Problems,
		format!("{} profiles resolved", Core.Profiles.len()),
	));

	// 2. Every feature a profile publishes is declared by its owning crate:
	//    `RestReactorBuild` by Rest (only for Rest-kind Browser/Node -reactor
	//    profiles), every other feature by Mountain.
	let mut Problems: Vec<String> = Vec::new();

	for Profile in &Core.Profiles {
		for Feature in &Profile.ProfileFeatures {
			if Feature == "RestReactorBuild" {
				if !(Profile.Reactor
					&& matches!(Profile.Shell.as_str(), "Browser" | "Node"))
				{
					Problems.push(format!(
						"{}: `RestReactorBuild` is selected by a non-Rest \
						 profile (Shell={}, Reactor={}); only Browser/Node \
						 -reactor profiles may select it",
						Profile.Profile, Profile.Shell, Profile.Reactor
					));
				}

				continue;
			}

			if !Manifest.Features.contains_key(Feature) {
				Problems.push(format!(
					"{}: feature `{Feature}` is not declared in {}",
					Profile.Profile,
					::FeatureMatrix::Contract::MountainManifest
				));
			}
		}
	}

	Invariants.push(Check(
		"features-declared",

		Problems,

		"every profile feature is declared by its owning crate (RestReactorBuild \
		 only on Rest-kind reactor profiles, all others in Mountain's [features])"
			.to_string(),
	));

	// 3. Every Route* gate compiles code.
	let mut Problems: Vec<String> = Vec::new();

	for Feature in Features {
		if Feature.Name.starts_with("Route") && Feature.CfgRefs == 0 {
			Problems.push(format!(
				"{}: Route feature gates no `cfg(feature)` site",
				Feature.Name
			));
		}
	}

	Invariants.push(Check(
		"route-features-gate-code",
		Problems,
		"every Route* feature gates at least one cfg(feature) site".to_string(),
	));

	// Composition and build-script gates carry no `cfg(feature)` site in
	// Mountain source: `FeatureCore`/`ReactorBackend` expand in Cargo and the
	// build-only gates are read from `CARGO_FEATURE_*` by the build script.
	let Is_Composition_Gate = |Name: &str| -> bool {
		Name == "FeatureCore"
			|| matches!(
				::FeatureCore::Registry::Feature::Find::Fn(Name)
					.map(|Row| Row.Policy),
				Some(
					::FeatureCore::Model::Policy::ReactorUmbrella
						| ::FeatureCore::Model::Policy::BuildOnly
				)
			)
	};

	// 4. Every declared feature (default set excluded) gates code.
	let mut Problems: Vec<String> = Vec::new();

	for Feature in Features {
		if Feature.CfgRefs == 0 && !Is_Composition_Gate(&Feature.Name) {
			Problems.push(format!(
				"{}: declared but gates no `cfg(feature)` site",
				Feature.Name
			));
		}
	}

	Invariants.push(Check(
		"declared-features-gate-code",

		Problems,

		"every declared feature except the FeatureCore/ReactorBackend composition gates and build-only gates gates at least one cfg(feature) site"
			.to_string(),
	));

	// 5. Every feature a profile selects gates code or is a composition/build
	//    gate.
	let mut Problems: Vec<String> = Vec::new();

	for Feature in Features {
		if Feature.SelectedCount > 0
			&& Feature.CfgRefs == 0
			&& !Is_Composition_Gate(&Feature.Name)
		{
			Problems.push(format!(
				"{}: selected by {} profile(s) but gates no code",
				Feature.Name, Feature.SelectedCount
			));
		}
	}

	Invariants.push(Check(
		"selected-features-gate-code",

		Problems,

		"every profile-selected feature gates code (FeatureCore/ReactorBackend are the composition umbrellas and ReactorBuild is the build-script gate)"
			.to_string(),
	));

	// 6. Mountain feature-table invariants are owned by
	//    Profile_Descriptor::Invariants; call the shared pure predicate.
	let Problems =
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_Mountain_Features(
			&Manifest.Features,
		);

	Invariants.push(Check(
		"mountain-feature-table",

		Problems,

		"FeatureCore implies all five route gates, ReactorBackend implies every other Reactor* gate, and all five route gates are declared"
			.to_string(),
	));

	// 6b. Intrinsic descriptor invariants + coverage (the same const predicates
	//     Profile_Descriptors.rs asserts at compile time), over the generated
	//     descriptors.
	let Descriptors = crate::Build::Resolution::Profile_Descriptor::All();

	Invariants.push(Check(
		"profile-descriptor-invariants",
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_All(
			Descriptors,
		),
		format!(
			"{} generated descriptors pass the intrinsic invariants",
			Descriptors.len()
		),
	));

	// 7. Every resolved capability value is one of the capability's values.
	let mut Problems: Vec<String> = Vec::new();

	for Profile in &Core.Profiles {
		for (Name, Value) in &Profile.Capabilities {
			match ::FeatureCore::Registry::Capability::Find::Fn(Name) {
				Some(Capability) => {
					if !Capability
						.Values
						.iter()
						.any(|Each| *Each == Value.as_str())
					{
						Problems.push(format!(
							"{}: {}={} not in [{}]",
							Profile.Profile,
							Name,
							Value,
							Capability.Values.join(",")
						));
					}
				},

				None => {
					Problems.push(format!(
						"{}: capability `{Name}` is not in the registry",
						Profile.Profile
					))
				},
			}
		}
	}

	Invariants.push(Check(
		"capabilities-valid",
		Problems,
		"every profile capability value is one of its allowed values"
			.to_string(),
	));

	// 8. Every capability default is one of its values.
	let mut Problems: Vec<String> = Vec::new();

	for Capability in ::FeatureCore::Registry::Capability::Capabilities::Fn() {
		if !Capability.Values.iter().any(|Each| *Each == Capability.Default) {
			Problems.push(format!(
				"{}: default `{}` not in allowed values",
				Capability.Name, Capability.Default
			));
		}
	}

	Invariants.push(Check(
		"capabilities-default-allowed",
		Problems,
		"every capability default is one of its allowed values".to_string(),
	));

	// 8b. Route-conditioned typed cells: every profile capability, feature and
	//     command path is one closed cell compared against the resolved route
	//     dimensions; an unknown or missing cell follows the invariants.
	let Cell_Problems =
		crate::FeatureCore::RoutePolicy::Problems(&Core.Profiles);

	Invariants.push(Check(
		"route-conditioned-cells",

		Cell_Problems,

		"every profile capability, feature and command path is one typed Stock/NativeGlue/Disabled cell compared against the route dimensions"
			.to_string(),
	));

	// 9. Every tier/flag-derived Cargo feature is declared and maps to a
	//    capability (or the truthy MistDNS flag handled by CargoFeatures::Of).
	let mut Problems: Vec<String> = Vec::new();

	for Row in ::FeatureCore::Registry::Tier::Feature_Rows::Fn() {
		let Key = Row.Key;

		let Feature = Row.Feature;

		if !Manifest.Features.contains_key(Feature) {
			Problems.push(format!(
				"derived feature `{Feature}` ({Key}) is not declared in Mountain"
			));
		}

		match Key.strip_prefix("Tier") {
			Some(Capability) => {
				if ::FeatureCore::Registry::Capability::Find::Fn(Capability)
					.is_none()
				{
					Problems.push(format!(
						"derived row key `{Key}` names no capability"
					));
				}
			},

			None => {
				Problems.push(format!(
					"derived row key `{Key}` is not a Tier<Capability> key"
				))
			},
		}
	}

	Invariants.push(Check(
		"tier-features-declared",

		Problems,

		"every tier/flag-derived Cargo feature is declared and keyed by a capability"
			.to_string(),
	));

	// 10. Every derived feature is merged into the profile that selects it.
	let mut Problems: Vec<String> = Vec::new();

	for Profile in &Core.Profiles {
		for Feature in &Profile.DerivedFeatures {
			if !Profile.CargoFeatures.iter().any(|Each| Each == Feature) {
				Problems.push(format!(
					"{}: derived feature `{Feature}` missing from CargoFeatures",
					Profile.Profile
				));
			}
		}
	}

	Invariants.push(Check(
		"derived-features-merged",

		Problems,

		"every tier/flag-derived feature is merged into its profile's CargoFeatures"
			.to_string(),
	));

	// 11. Every fact table exists and is non-empty.
	let mut Problems: Vec<String> = Vec::new();

	for Table in ::FeatureMatrix::Contract::FactTables {
		if Knowledge.Count(Table) == 0 {
			Problems.push(format!(
				"{Table}: typed fact table missing or empty in Target/Knowledge.redb"
			));
		}
	}

	Invariants.push(Check(
		"facts-present",
		Problems,
		format!(
			"{} required fact tables are non-empty (optional: {})",
			::FeatureMatrix::Contract::FactTables.len(),
			::FeatureMatrix::Contract::OptionalFactTables.join(", ")
		),
	));

	// 12. Sided distributions sum to their table counts.
	let mut Problems: Vec<String> = Vec::new();

	for (Table, By_Side) in [
		("services", &Knowledge.ServicesBySide),
		("channels", &Knowledge.ChannelsBySide),
		("commands", &Knowledge.CommandsBySide),
	] {
		let Sum: usize = By_Side.values().sum();

		if Sum != Knowledge.Count(Table) {
			Problems.push(format!(
				"{Table}: Side sum {Sum} != count {}",
				Knowledge.Count(Table)
			));
		}
	}

	Invariants.push(Check(
		"knowledge-sides-consistent",
		Problems,
		"every sided fact table's Side distribution sums to its row count"
			.to_string(),
	));

	// --- Non-fatal gaps -----------------------------------------------------

	let Opt_In: Vec<String> = Features
		.iter()
		.filter(|Each| {
			Each.Category == "OptIn"
				&& Each.SelectedCount == 0
				&& !Each.DefaultMember
				&& !Each.UmbrellaMember
		})
		.map(|Each| format!("{}({} cfg)", Each.Name, Each.CfgRefs))
		.collect();

	if !Opt_In.is_empty() {
		Gaps.push(GapRow {
			ID: "opt-in-features-unselected".to_string(),
			Detail: format!(
				"{} declared feature(s) are compiled only when an explicit \
				 `--features`/CargoFeatures opt-in names them; no generated \
				 profile selects them: {}",
				Opt_In.len(),
				Opt_In.join(", ")
			),
		});
	}

	let Default_Only: Vec<String> = Features
		.iter()
		.filter(|Each| {
			Each.DefaultMember
				&& Each.SelectedCount == 0
				&& Each.Name != "ExtensionHostCocoon"
		})
		.map(|Each| Each.Name.clone())
		.collect();

	if !Default_Only.is_empty() {
		Gaps.push(GapRow {
			ID: "default-only-features".to_string(),
			Detail: format!(
				"selected through Cargo `default` only, never named by a \
				 profile (so `--no-default-features` drops them): {}",
				Default_Only.join(", ")
			),
		});
	}

	let Build_Only: Vec<String> = Features
		.iter()
		.filter(|Each| Each.Category == "BuildOnly")
		.map(|Each| Each.Name.clone())
		.collect();

	if !Build_Only.is_empty() {
		Gaps.push(GapRow {
			ID: "build-only-features".to_string(),
			Detail: format!(
				"build-script-only gates (no runtime dependency): {}",
				Build_Only.join(", ")
			),
		});
	}

	for Row in ::FeatureCore::Registry::Tier::Feature_Rows::Fn() {
		let Key = Row.Key;

		let Value = Row.Value;

		let Feature = Row.Feature;

		if {
			let Eliminated: Vec<&str> = Core
				.Profiles
				.iter()
				.filter(|Each| {
					Each.DerivedFeatures.iter().any(|F| F.as_str() == Feature)
				})
				.map(|Each| Each.Profile.as_str())
				.collect();

			Eliminated
		}
		.is_empty()
		{
			Gaps.push(GapRow {
				ID: format!("overlay-only-tier-feature:{Feature}"),
				Detail: format!(
					"`{Key}={Value}` selects `{Feature}`, but 0 of {} \
					 generated profiles resolve that value; only an overlay or \
					 `--Variant` build that sets it does (the build publisher \
					 merges the feature from the resolved environment)",
					Core.Profiles.len()
				),
			});
		}
	}

	(Invariants, Gaps)
}

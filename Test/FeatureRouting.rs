//! # LibraryMaintain::Test::FeatureRouting: unified feature core and per-flavor routing parity
//!
//! ## Contract
//!
//! - `composes_unified_core_for_every_profile`: all 96 resolved profiles (48
//!   base + 48 `-reactor`, every shell/flavor) compose exactly `FeatureCore`,
//!   then `ReactorBackend` for the Reactor plan, then `RestReactorBuild` for a
//!   Rest-kind Reactor profile, then `DevLog` for a debug profile. No flavor
//!   omits a core capability at compile time.
//! - `keeps_descriptors_and_composer_in_agreement`: the generated descriptor
//!   `Features` and the shared composer agree for every profile, with and
//!   without a supplied feature list.
//! - `uses_unified_layout_in_committed_descriptors`: the committed generated
//!   table uses the unified layout (requires `Maintain Template` / `Maintain
//!   Codegen Profiles` after the composer change).
//! - `declares_unified_core_in_mountain_default`: Mountain's manifest declares
//!   `FeatureCore` with all five route capabilities and includes it in
//!   `default`.
//! - `shares_core_across_both_plans`: a base profile and its `-reactor`
//!   variation compile the same core and carry the same generated runtime
//!   route-branch adapter (`Route_Features`); only the plan umbrella (and the
//!   Rest Reactor gate for Rest-kind shells) differs.
//! - `routes_rest_kind_aliases_to_rest_features`: Browser/Node aliases target
//!   `-p Rest` with only Rest-declared features; Mountain aliases carry the
//!   full unified feature list.
//!
//! Run with `cargo test -p Maintain --test FeatureRouting` (opt-in test target;
//! a normal build never compiles or runs it). The test never writes.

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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use LibraryMaintain::{
	Build::Resolution::{
		Profile_Descriptor::{self, Invariants},
		Route::Output::{Cargo_Features, Features as Route_Features},
	},
	Configuration,
	Template::Profiles::{Render, Resolve, Source},
};

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

fn resolved() -> Vec<Resolve::Resolved> {
	let Root = root();

	let Config = Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
		.expect("land configuration parses");

	let Pairings = Source::Fn(&Root).expect("pairing source parses");

	Resolve::All(&Root, &Config, &Pairings)
		.expect("every route profile resolves")
}

#[test]
fn composes_unified_core_for_every_profile() {
	let Profiles = resolved();

	assert_eq!(Profiles.len(), 96, "48 base + 48 -reactor profiles");

	for Profile in &Profiles {
		let Rest_Kind = Route_Features::Is_Rest_Shell(&Profile.Shell);

		let mut Expected = vec![Route_Features::Core_Feature.to_string()];

		if Profile.Reactor {
			Expected.push(String::from("ReactorBackend"));
		}

		if Profile.Reactor && Rest_Kind {
			Expected.push(String::from("RestReactorBuild"));
		}

		if Profile.DevLog {
			Expected.push(String::from("DevLog"));
		}

		assert_eq!(
			Profile.Features, Expected,
			"{} must compose the unified core plus its plan, Rest gate and DevLog",
			Profile.Name
		);
	}
}

#[test]
fn keeps_descriptors_and_composer_in_agreement() {
	let Descriptors = Profile_Descriptor::All();

	assert_eq!(Descriptors.len(), 96);

	let Findings = Invariants::Check_All(Descriptors);

	assert!(
		Findings.is_empty(),
		"profile descriptor invariants failed:\n{}",
		Findings.join("\n")
	);

	for Descriptor in Descriptors {
		let Expected: Vec<String> = Descriptor
			.Features
			.iter()
			.map(|Each| (*Each).to_string())
			.collect();

		assert_eq!(
			Cargo_Features::From_Descriptor(Descriptor, None),
			Expected,
			"{}: composer without supplied features",
			Descriptor.Name
		);

		let Supplied = Descriptor.Features.join(",");

		assert_eq!(
			Cargo_Features::From_Descriptor(
				Descriptor,
				Some(Supplied.as_str())
			),
			Expected,
			"{}: composer with the generated CargoFeatures list stays deduplicated",
			Descriptor.Name
		);
	}
}

#[test]
fn uses_unified_layout_in_committed_descriptors() {
	for Descriptor in Profile_Descriptor::All() {
		assert_eq!(
			Descriptor.Features.first().copied(),
			Some(Route_Features::Core_Feature),
			"{}: every committed descriptor composes FeatureCore first (regenerate with Maintain Template)",
			Descriptor.Name
		);

		if Descriptor.Reactor {
			assert_eq!(
				Descriptor.Features.get(1).copied(),
				Some("ReactorBackend"),
				"{}: Reactor plan umbrella follows FeatureCore",
				Descriptor.Name
			);
		} else {
			assert!(
				!Descriptor.Features.contains(&"ReactorBackend"),
				"{}: base profile stays on the non-Reactor plan",
				Descriptor.Name
			);
		}
	}
}

#[test]
fn declares_unified_core_in_mountain_default() {
	let Text =
		std::fs::read_to_string(root().join("Element/Mountain/Cargo.toml"))
			.expect("Mountain manifest");

	let Value: toml::Value =
		toml::from_str(&Text).expect("Mountain manifest parses");

	let Features = Value
		.get("features")
		.and_then(toml::Value::as_table)
		.expect("Mountain [features] table");

	assert!(
		Features
			.get("default")
			.and_then(toml::Value::as_array)
			.expect("Mountain default feature list")
			.iter()
			.any(|Each| Each.as_str() == Some("FeatureCore")),
		"Mountain default must include the unified FeatureCore"
	);

	let Core = Features
		.get("FeatureCore")
		.and_then(toml::Value::as_array)
		.expect("Mountain FeatureCore feature");

	let Core_Members: BBTreeSet<&str> =
		Core.iter().filter_map(toml::Value::as_str).collect();

	for Gate in Route_Features::Core_Route_Gates {
		assert!(
			Core_Members.contains(Gate),
			"FeatureCore must imply the route capability {Gate}"
		);
	}
}

#[test]
fn shares_core_across_both_plans() {
	fn Core_Of(Features: &[&str]) -> Vec<String> {
		Features
			.iter()
			.copied()
			.filter(|Feature| {
				!matches!(
					*Feature,
					"ReactorBackend" | "RestReactorBuild" | "DevLog"
				)
			})
			.map(str::to_string)
			.collect()
	}

	for Base in Profile_Descriptor::All().iter().filter(|Each| !Each.Reactor) {
		let Reactor_Name = format!("{}-reactor", Base.Name);

		let Reactor =
			Profile_Descriptor::Find(&Reactor_Name).unwrap_or_else(|| {
				panic!("{}: missing -reactor variation", Base.Name)
			});

		assert_eq!(
			Core_Of(Base.Features),
			vec![Route_Features::Core_Feature.to_string()],
			"{}: base plan compiles only the unified core",
			Base.Name
		);

		assert_eq!(
			Core_Of(Reactor.Features),
			vec![Route_Features::Core_Feature.to_string()],
			"{}: Reactor plan compiles the same unified core",
			Reactor.Name
		);

		assert_eq!(
			Base.Route_Features, Reactor.Route_Features,
			"{}: both plans activate the same flavor route branches at runtime",
			Base.Name
		);

		assert_eq!(Base.Shell, Reactor.Shell);

		assert_eq!(Base.Workbench, Reactor.Workbench);

		assert_eq!(Base.ExtensionHost, Reactor.ExtensionHost);

		assert_eq!(Base.Transport, Reactor.Transport);
	}
}

#[test]
fn routes_rest_kind_aliases_to_rest_features() {
	let Profiles = resolved();

	let Aliases = Render::Aliases::Fn(&Profiles).expect("aliases render");

	for Profile in &Profiles {
		if Route_Features::Is_Rest_Shell(&Profile.Shell) {
			let Expected = match Profile.Reactor {
				true => vec![String::from("RestReactorBuild")],

				false => Vec::new(),
			};

			assert_eq!(Profile.Alias_Package, "Rest", "{}", Profile.Name);

			assert_eq!(
				Profile.Alias_Features, Expected,
				"{}: Rest aliases carry only Rest-declared features",
				Profile.Name
			);

			let Build = format!(
				"land-{} = \"--config .config/land/generated/profiles/{}.toml build -p Rest",
				Profile.Name, Profile.Name
			);

			assert!(
				Aliases.contains(&Build),
				"{}: Rest alias must build the Rest package",
				Profile.Name
			);
		} else {
			assert_eq!(Profile.Alias_Package, "Mountain", "{}", Profile.Name);

			assert_eq!(
				Profile.Alias_Features, Profile.Features,
				"{}: Mountain aliases carry the full unified feature list",
				Profile.Name
			);
		}
	}
}

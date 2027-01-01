//! # Test::Gate::Gate::Profile_Invariants: profile x feature x host invariants
//!
//! ## Contract
//!
//! - `Invalid_Combinations_Are_Refused`: mutated descriptors prove each rule
//!   rejects a contradictory Reactor, feature, route-gate, host or Electron
//!   mapping with a named reason instead of passing silently.
//! - `Mountain_Umbrella_And_Route_Gates_Are_Enforced`: removing a route gate or
//!   a Reactor umbrella member or the build-dependency forward from the
//!   Mountain feature table is refused, and an undeclared forward is refused.
//! - `Host_Facts_Apply_Only_To_Tauri_Shells`: a capability or plugin fact
//!   failure names every Tauri-shell profile and leaves Electron/Browser/Node
//!   profiles alone.
//!
//! ## Limits
//!
//! - Does not run cargo or regenerate descriptors; reads the current generated
//!   table and manifests. The positive live-tree pass is the
//!   `ProfileMatrixCheck` gate (`Gate::Check::Surface::Profile_Matrix_Check`),
//!   and the generated compile-time assertions are proved by compiling
//!   Maintain.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use LibraryMaintain::Build::Resolution::Profile_Descriptor::{
	Descriptor,
	Invariants,
};

fn Root() -> std::path::PathBuf { Runtime::Root::Fn::Fn().expect("Land root") }

fn Features_Of(Relative:&str) -> BBTreeMap<String, Vec<String>> {

	{
		let Eliminated:toml::Value = toml::from_str(
			&std::fs::read_to_string(Root().join(Relative))
				.expect("read Cargo manifest"),
		)
		.expect("parse Cargo manifest");

		Eliminated
	}
	.get("features")
	.and_then(toml::Value::as_table)
	.expect("[features] table")
	.iter()
	.map(|(Name, Value)| {
		(
			Name.clone(),

			Value
				.as_array()
				.map(|Each| {
					Each.iter()
						.filter_map(toml::Value::as_str)
						.map(str::to_string)
						.collect()
				})
				.unwrap_or_default(),
		)
	})
	.collect()
}

fn Descriptor_Named(Name:&str) -> Descriptor {

	*LibraryMaintain::Build::Resolution::Profile_Descriptor::Find(Name)
		.unwrap_or_else(|| panic!("descriptor {Name} exists"))
}

#[test]
fn Invalid_Combinations_Are_Refused() {

	let Production = Descriptor_Named("production");

	assert!(Invariants::Check(&Production).is_empty());

	// Reactor flag on a base-named descriptor.
	let mut Bad_Reactor = Production;

	Bad_Reactor.Reactor = true;

	let Reasons = Invariants::Check(&Bad_Reactor);

	assert!(
		Reasons.iter().any(|Each| Each.contains("name/base/reactor/icon")),

		"{Reasons:?}"
	);

	// Rest-kind reactor without RestReactorBuild.
	let Server_Node_Reactor =
		Descriptor_Named("production-server-node-reactor");

	let mut Missing_Rest = Server_Node_Reactor;

	Missing_Rest.Features = &["FeatureCore", "ReactorBackend", "RouteServer"];

	let Reasons = Invariants::Check(&Missing_Rest);

	assert!(
		Reasons.iter().any(|Each| Each.contains("Rest-kind Reactor")),

		"{Reasons:?}"
	);

	assert!(
		Reasons
			.iter()
			.any(|Each| Each.contains("canonical feature composition")),

		"{Reasons:?}"
	);

	// RestReactorBuild on a non-Rest (Tauri) reactor.
	let Production_Reactor = Descriptor_Named("production-reactor");

	let mut Extra_Rest = Production_Reactor;

	Extra_Rest.Features =
		&["FeatureCore", "ReactorBackend", "RestReactorBuild"];

	let Reasons = Invariants::Check(&Extra_Rest);

	assert!(
		Reasons.iter().any(|Each| Each.contains("Rest-kind Reactor")),

		"{Reasons:?}"
	);

	// Embedded workbench without RouteEmbedded.
	let Embedded = Descriptor_Named("production-embedded");

	let mut Missing_Embedded = Embedded;

	Missing_Embedded.Route_Features =
		&["RouteWindow", "RouteIPC", "RouteCocoon"];

	Missing_Embedded.Features = &["FeatureCore"];

	let Reasons = Invariants::Check(&Missing_Embedded);

	assert!(
		Reasons.iter().any(|Each| {
			Each.contains("Route_Features") && Each.contains("RouteEmbedded")
		}),

		"{Reasons:?}"
	);

	// Tauri shell carrying an Electron variant/pack marker.
	let mut Tauri_Electron = Production;

	Tauri_Electron.Variant = "Electron";

	let Reasons = Invariants::Check(&Tauri_Electron);

	assert!(
		Reasons.iter().any(|Each| Each.contains("Tauri-shell mapping failed")),

		"{Reasons:?}"
	);

	// Electron shell with Tauri transport.
	let Electron = Descriptor_Named("debug-electron");

	assert!(Invariants::Check(&Electron).is_empty());

	let mut Bad_Electron = Electron;

	Bad_Electron.Transport = "TauriIPC";

	let Reasons = Invariants::Check(&Bad_Electron);

	assert!(
		Reasons
			.iter()
			.any(|Each| Each.contains("Electron-shell mapping failed")),

		"{Reasons:?}"
	);

	// Undeclared feature.
	let Mountain:BBTreeSet<String> = ["ReactorBackend", "RouteWindow"]
		.into_iter()
		.map(str::to_string)
		.collect();

	let Rest:BBTreeSet<String> = BBTreeSet::new();

	let mut Undeclared = Production;

	Undeclared.Features = &["NotADeclaredFeature"];

	let Reasons = Invariants::Check_Declared(&Undeclared, &Mountain, &Rest);

	assert!(
		Reasons.iter().any(|Each| {
			Each.contains("NotADeclaredFeature") && Each.contains("Mountain")
		}),

		"{Reasons:?}"
	);

	// Missing base/reactor pair and duplicate names.
	let All = LibraryMaintain::Build::Resolution::Profile_Descriptor::All();

	let Missing_Last = Invariants::Check_Coverage(&All[..All.len() - 1]);

	assert!(
		Missing_Last
			.iter()
			.any(|Each| Each.contains("no generated -reactor variation")),

		"{Missing_Last:?}"
	);

	let Mutated:Vec<Descriptor> =
		All.iter().copied().chain(std::iter::once(All[0])).collect();

	let Duplicate = Invariants::Check_Coverage(&Mutated);

	assert!(
		Duplicate.iter().any(|Each| Each.contains("duplicate descriptor name")),

		"{Duplicate:?}"
	);
}

#[test]
fn Mountain_Umbrella_And_Route_Gates_Are_Enforced() {

	let Mountain = Features_Of("Element/Mountain/Cargo.toml");

	let mut Missing_Gate = Mountain.clone();

	Missing_Gate.remove("RouteEmbedded");

	let Reasons = Invariants::Check_Mountain_Features(&Missing_Gate);

	assert!(
		Reasons.iter().any(|Each| {
			Each.contains("RouteEmbedded")

				&& Each.contains("not a declared feature")
		}),

		"{Reasons:?}"
	);

	let mut Missing_Umbrella = Mountain;

	if let Some(Umbrella) = Missing_Umbrella.get_mut("ReactorBackend") {
		Umbrella.retain(|Each| Each != "ReactorTerminal");
	}

	let Reasons = Invariants::Check_Mountain_Features(&Missing_Umbrella);

	assert!(
		Reasons.iter().any(|Each| {
			Each.contains("ReactorBackend") && Each.contains("ReactorTerminal")
		}),

		"{Reasons:?}"
	);

	// The unified core must imply every route capability; removing one from
	// FeatureCore is refused even though the gate itself stays declared.
	let mut Missing_Core_Gate = Features_Of("Element/Mountain/Cargo.toml");

	if let Some(Core) = Missing_Core_Gate.get_mut("FeatureCore") {
		Core.retain(|Each| Each != "RouteEmbedded");
	}

	let Reasons = Invariants::Check_Mountain_Features(&Missing_Core_Gate);

	assert!(
		Reasons.iter().any(|Each| {
			Each.contains("FeatureCore") && Each.contains("RouteEmbedded")
		}),

		"{Reasons:?}"
	);

	// The Reactor plan forwards the build-script leaf's Reactor feature: the
	// live manifest passes, removing the forward is refused, and an undeclared
	// forward is refused.
	let Live = Features_Of("Element/Mountain/Cargo.toml");

	let Reasons = Invariants::Check_Mountain_Features(&Live);

	assert!(Reasons.is_empty(), "{Reasons:?}");

	let mut Missing_Forward = Live.clone();

	if let Some(Umbrella) = Missing_Forward.get_mut("ReactorBackend") {
		Umbrella.retain(|Each| Each != "MountainComposition/Reactor");
	}

	let Reasons = Invariants::Check_Mountain_Features(&Missing_Forward);

	assert!(
		Reasons.iter().any(|Each| {
			Each.contains("ReactorBackend")

				&& Each.contains("MountainComposition/Reactor")
		}),

		"{Reasons:?}"
	);

	let mut Stray_Forward = Live;

	if let Some(Umbrella) = Stray_Forward.get_mut("ReactorBackend") {
		Umbrella.push(String::from("Other/Feature"));
	}

	let Reasons = Invariants::Check_Mountain_Features(&Stray_Forward);

	assert!(
		Reasons.iter().any(|Each| Each.contains("Other/Feature")),

		"{Reasons:?}"
	);
}

#[test]
fn Host_Facts_Apply_Only_To_Tauri_Shells() {

	let Descriptors =
		LibraryMaintain::Build::Resolution::Profile_Descriptor::All();

	let Facts = Invariants::Host_Facts {
		Capability_Errors:vec![String::from(
			"Element/Mountain/capabilities/default.json: missing",
		)],

		Plugin_Errors:vec![String::from(
			"plugin used in Mountain source is not declared",
		)],
	};

	let Findings = Invariants::Check_All_Host_Facts(Descriptors, &Facts);

	assert!(!Findings.is_empty());

	assert!(
		Findings.iter().any(|Each| {
			Each.contains("production-sidecar")

				&& Each.contains("capability requirement")
		}),

		"{Findings:?}"
	);

	assert!(
		Findings.iter().any(|Each| {
			Each.contains("production-sidecar")

				&& Each.contains("plugin requirement")
		}),

		"{Findings:?}"
	);

	assert!(
		!Findings.iter().any(|Each| Each.contains("debug-electron")),

		"Electron/Browser/Node profiles do not require the Tauri capability surface"
	);

	let Electron = Descriptor_Named("debug-electron");

	assert!(Invariants::Check_Host_Facts(&Electron, &Facts).is_empty());

	let Tauri = Descriptor_Named("production");

	assert_eq!(Invariants::Check_Host_Facts(&Tauri, &Facts).len(), 2);
}

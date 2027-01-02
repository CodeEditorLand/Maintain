//! # LibraryMaintain::Test::DCEConsumers: typed KnowledgeDCE decisions drive Rest's disable policy, the build host resolver and the Wind route helper
//!
//! These tests cover consumer behavior:
//! - Rest's disable witness and the ServiceGraph projection follow the typed owners;
//!   `KnowledgeDCEServicesCheck` owns witness count/vendored-source agreement;
//! - every `DisabledImpact` registrant that is a witness selection is withheld
//!   by `Rest::Disable::Retained`;
//! - the build host resolver follows typed `Decide::Decision` host/embedded-assets
//!   flags for representative profiles, including forced-embed and Tauri-Server;
//! - typed `RouteDispatch`/`__LAND_ROUTE_DISPATCH__`/IPC-tier behavior agrees;
//!   `KnowledgeDCERouteCheck` owns generated RouteDispatch.ts freshness.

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
use LibraryMaintain::KnowledgeDCE::{
	Contract,
	Decide,
	Graph,
	Ingest,
	JSON,
	Plan,
};

use LibraryMaintain::Gate::Checks;

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

fn resolved(Environment: &BBTreeMap<String, String>) -> (String, bool, String) {
	let mut Merged: bbtree::unsync::BBTreeMap<String, String> =
		Default::default();

	for (Key, Value) in Environment {
		let _ = Merged.insert(Key.clone(), Value.clone());
	}

	let Resolution = LibraryMaintain::Build::Resolution::Host::Resolve::Fn(
		&Merged, "Mountain",
	)
	.expect("host resolution");

	(Resolution.Host, Resolution.EmbeddedAssets, Resolution.FrontendDist)
}

#[test]
fn rest_witness_has_no_stale_update_module_and_servicegraph_projection_follows_it() {
	let Witness = Rest::Disable::Witness::Fn();

	assert!(!Witness.is_empty(), "Rest::Disable::Witness must not be empty");

	assert!(Witness.iter().all(|Each| {
		!Each.Module.starts_with("workbench/contrib/update/")
	}));

	assert!(Witness.iter().any(|Each| {
		Each.Module
			== "workbench/contrib/processExplorer/electron-browser/processExplorer.contribution.js"
	}));

	for Each in &Witness {
		if Each.Module.contains("/issue/") {
			assert!(
				Rest::Disable::Retained::Fn(Each),
				"retained issue contribution {} must not be blanked",
				Each.Module
			);
		}
	}

	let Projected = ::ServiceGraph::DisableWitnessModules::Fn();

	assert_eq!(
		Projected.len(),
		Witness.len(),
		"ServiceGraph::DisableWitnessModules projects Rest::Disable::Witness one-to-one"
	);

	for Each in &Witness {
		let Source = format!(
			"vs/{}",
			Each.Module.trim_start_matches('/').replace(".js", ".ts")
		);

		assert!(
			Projected.contains(&Source),
			"projection contains {Source} for witness module {}",
			Each.Module
		);
	}

	Checks::Find("KnowledgeDCEServicesCheck")
		.expect("KnowledgeDCEServicesCheck gate row")
		.Run(&root())
		.expect("Rest::Disable::Witness, service graph projection and vendored modules agree");
}

#[test]
fn disabled_impact_registrants_are_withheld_by_rest_retained() {
	let Options = ::ServiceGraph::Options::ServiceGraphOptionsRow {
		Witness: false,
		..Default::default()
	};

	let Validation = ::ServiceGraph::Validate::Fn(&root(), &Options)
		.expect("service graph validates");

	let Witness = Rest::Disable::Witness::Fn();

	let Projected = ::ServiceGraph::DisableWitnessModules::Fn();

	let Impact =
		::ServiceGraph::DisabledImpact::Fn(&Validation.Graph, &Projected);

	assert!(
		!Impact.is_empty(),
		"the issue contribution witness modules still have outside consumers"
	);

	for Row in &Impact {
		for Registrant in &Row.registrants {
			let Some(Index) =
				Projected.iter().position(|Each| Each == Registrant)
			else {
				panic!(
					"impact registrant {Registrant} is not a projected witness module"
				);
			};

			assert!(
				Rest::Disable::Retained::Fn(&Witness[Index]),
				"impact registrant {Registrant} (service {}) must be withheld by Rest::Disable::Retained",
				Row.service
			);
		}
	}
}

#[test]
fn host_resolution_follows_typed_knowledge_dce_decisions() {
	let Ingested = Ingest::Fn(&root()).expect("ingest");

	let Graph = Graph::Build(&Ingested.Values);

	let Decisions = Decide::DecideProfiles(&Graph, &Ingested.Values);

	for Name in [
		"debug-embedded",
		"debug",
		"production-server",
		"production-ipc",
		"debug-server",
		"web-browser",
	] {
		let Decision = &Decisions.Profiles[Name];

		let (Host, EmbeddedAssets, FrontendDist) =
			resolved(&Ingested.Values.ProfileEnvs[Name]);

		assert_eq!(Host, Decision.Host, "profile {Name}: host");

		assert_eq!(
			EmbeddedAssets, Decision.EmbeddedAssets,
			"profile {Name}: embedded-scheme flag"
		);

		let URL = FrontendDist.starts_with("http://")
			|| FrontendDist.starts_with("https://");

		if Decision.Host == "Tauri-Server" {
			assert!(URL, "profile {Name}: Tauri-Server loads a URL");

			assert!(
				!Decision.EmbeddedAssets,
				"profile {Name}: Tauri-Server never embeds the frontend"
			);
		} else {
			assert!(
				!URL,
				"profile {Name}: host {} embeds Target/frontend",
				Decision.Host
			);

			assert!(
				Decision.EmbeddedAssets,
				"profile {Name}: host {} reports EmbeddedAssets",
				Decision.Host
			);
		}
	}

	// Forced-embed regression case: `debug-embedded` has FileSystem scheme but
	// the Embedded preset still resolves the embedded host.
	assert_eq!(Decisions.Profiles["debug-embedded"].Host, "Tauri-Embed");

	assert!(Decisions.Profiles["debug-embedded"].EmbeddedAssets);

	// The disk-scheme debug host embeds Target/frontend too, so
	// `EmbeddedAssets` is true for `Tauri` as well; only `Tauri-Server` must
	// never embed.
	assert_eq!(Decisions.Profiles["debug"].Host, "Tauri");

	assert!(Decisions.Profiles["debug"].EmbeddedAssets);

	assert_eq!(Decisions.Profiles["production-server"].Host, "Tauri-Server");

	assert!(!Decisions.Profiles["production-server"].EmbeddedAssets);
}

#[test]
fn typed_route_dispatch_feeds_the_generated_wind_helper() {
	let Ingested = Ingest::Fn(&root()).expect("ingest");

	let Graph = Graph::Build(&Ingested.Values);

	let Decisions = Decide::DecideProfiles(&Graph, &Ingested.Values);

	let Values = &Ingested.Values;

	for Name in ["production-ipc", "debug", "production-server"] {
		let Decision = &Decisions.Profiles[Name];

		for Prefix in Values
			.ChannelRouteTier
			.keys()
			.chain(Values.MountainOwnedRoutes.iter())
		{
			assert!(
				Decision.RouteDispatch.contains_key(Prefix),
				"profile {Name}: dispatch covers {Prefix}"
			);
		}

		let Expected = JSON::Compact(&JSON::StrMap(&Decision.RouteDispatch));

		assert_eq!(
			Decision
				.Defines
				.get("__LAND_ROUTE_DISPATCH__")
				.and_then(|Each| Each.as_deref())
				.expect("__LAND_ROUTE_DISPATCH__ define"),
			Expected,
			"profile {Name}: define is the compact dispatch literal"
		);

		let Row = Plan::IPC_Tiers(Decision);

		assert_eq!(
			Row["Prefixes"].as_array().map(|Each| Each.len()),
			Some(Decision.RouteDispatch.len()),
			"profile {Name}: IPC_Tiers.Prefixes equals the dispatch keys"
		);

		let Reachable: Vec<&str> = Row["ReachableRoutePrefixes"]
			.as_array()
			.map(|Each| Each.iter().filter_map(|Item| Item.as_str()).collect())
			.unwrap_or_default();

		let Expected_Reachable: Vec<&str> = Decision
			.RouteDispatch
			.iter()
			.filter(|(_, Tier)| Contract::HostTiers.contains(&Tier.as_str()))
			.map(|(Prefix, _)| Prefix.as_str())
			.collect();

		assert_eq!(
			Reachable, Expected_Reachable,
			"profile {Name}: ReachableRoutePrefixes are the host-tier entries"
		);
	}

	Checks::Find("KnowledgeDCERouteCheck")
		.expect("KnowledgeDCERouteCheck gate row")
		.Run(&root())
		.expect("typed route dispatch and the generated Wind helper agree");
}

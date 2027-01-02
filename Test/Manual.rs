//! # LibraryMaintain::Test::Manual: the generated build manual catalog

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

use bbtree::unsync::BBTreeMap;
use ::Manual::{Generator_ID, Pages, Render, Text};
use LibraryMaintain::Manual::Catalog;

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn catalog_covers_every_build_dimension() {
	let Catalog = Catalog::Fn(&root()).expect("manual catalog");

	let Descriptors = LibraryMaintain::Build::Resolution::Profile_Descriptor::All();

	assert_eq!(
		Catalog.Profiles.len(),
		Descriptors.len(),
		"catalog profiles match the generated route profile descriptors"
	);

	let Reactor_Descriptors =
		Descriptors.iter().filter(|Each| Each.Reactor).count();

	assert_eq!(
		Catalog
			.Profiles
			.iter()
			.filter(|Each| Each.Name.ends_with("-reactor"))
			.count(),
		Reactor_Descriptors,
		"every Reactor descriptor has its -reactor variation"
	);

	assert_eq!(
		Catalog.Presets.len(),
		Common::Domain::Route::Presets::Const::Const.len(),
		"catalog presets match the canonical Common route presets"
	);

	assert_eq!(
		Catalog.Shells.len(),
		Common::Domain::RouteShell::Table::Const.len(),
		"catalog shells match the canonical RouteShell table"
	);

	assert_eq!(
		Catalog.Flavors.len(),
		6,
		"five flavor overlays plus the no-overlay Default"
	);

	assert_eq!(Catalog.Icons.len(), 7, "seven icon variants");

	for Profile in &Catalog.Profiles {
		assert!(
			Catalog.Icons.iter().any(|Each| Each.Key == Profile.IconKey),
			"{} icon {} has a generated entry",
			Profile.Name,
			Profile.IconKey
		);

		if Profile.Name.ends_with("-reactor") {
			assert_eq!(
				Profile.IconKey, "reactor",
				"{} uses the Reactor icon",
				Profile.Name
			);

			assert_eq!(
				Profile.Features.first().map(String::as_str),
				Some("FeatureCore"),
				"{} composes the unified feature core",
				Profile.Name
			);

			assert_eq!(
				Profile.Features.get(1).map(String::as_str),
				Some("ReactorBackend"),
				"{} adds ReactorBackend after FeatureCore",
				Profile.Name
			);

			assert!(
				Profile.Environment.get("CargoFeatures").is_some_and(|Each| {
					Each.starts_with("FeatureCore,ReactorBackend")
				}),
				"{} publishes Reactor CargoFeatures",
				Profile.Name
			);

			assert_eq!(
				Profile.Environment.get("IconVariant").map(String::as_str),
				Some("reactor"),
				"{} publishes IconVariant=reactor",
				Profile.Name
			);

			assert!(
				Catalog.Profiles.iter().any(|Each| {
					Each.Name == Profile.Name.trim_end_matches("-reactor")
				}),
				"{} has its base profile",
				Profile.Name
			);
		} else {
			assert_ne!(
				Profile.IconKey, "reactor",
				"{} keeps its base icon",
				Profile.Name
			);

			assert!(
				!Profile.Features.iter().any(|Each| Each == "ReactorBackend"),
				"{} stays non-Reactor",
				Profile.Name
			);
		}
	}

	for Name in
		["Default", "RustOnly", "NodeFirst", "Full", "Bundled", "Reactor"]
	{
		assert!(
			Catalog.Flavors.iter().any(|Each| Each.Name == Name),
			"flavor {Name} is catalogued"
		);
	}
}

#[test]
fn profile_pages_include_icon_route_and_commands() {
	let Catalog = Catalog::Fn(&root()).expect("manual catalog");

	let Profile = Catalog
		.Profiles
		.iter()
		.find(|Each| Each.Name == "debug-bundled")
		.expect("debug-bundled profile");

	let Page = Render::Profile::Fn(&Catalog, Profile).expect("profile page");

	assert!(Page.contains("Maintain Build --Profile debug-bundled"));

	assert!(Page.contains("../Assets/Icons/bundled/icon.png"));

	assert!(!Page.contains("ReactorBackend"));

	assert!(Page.lines().take(16).any(|Line| {
		Hosted::Provenance::Match::Fn(Line, Generator_ID, None)
	}));

	let Reactor_Profile = Catalog
		.Profiles
		.iter()
		.find(|Each| Each.Name == "debug-bundled-reactor")
		.expect("debug-bundled-reactor profile");

	let Reactor_Page = Render::Profile::Fn(&Catalog, Reactor_Profile)
		.expect("reactor profile page");

	assert!(
		Reactor_Page.contains("Maintain Build --Profile debug-bundled-reactor")
	);

	assert!(Reactor_Page.contains("../Assets/Icons/reactor/icon.png"));

	assert!(Reactor_Page.contains("ReactorBackend"));

	assert!(Reactor_Page.contains("Reactor variation"));

	let Index = Render::Index::Fn(&Catalog).expect("manual index");

	assert!(Index.contains("Profiles/debug-bundled.md"));

	assert!(Index.contains("Flavors/Default.md"));

	assert!(Index.contains("Shells/Bundled-Workbench.md"));

	assert!(Index.contains("Reactor.md"));

	assert!(Index.contains("Assets/Icons/reactor/icon.png"));

	assert!(Index.contains("Reactor and Proactor cores"));
}

#[test]
fn every_build_has_authored_text() {
	let Catalog = Catalog::Fn(&root()).expect("manual catalog");

	for Profile in &Catalog.Profiles {
		let Key = format!("Profiles/{}", Profile.Name);

		assert!(
			Catalog.Templates.contains_key(&Key),
			"{Key} has an authored template"
		);
	}

	for Flavor in &Catalog.Flavors {
		let Key = format!("Flavors/{}", Flavor.Name);

		assert!(
			Catalog.Templates.contains_key(&Key),
			"{Key} has an authored template"
		);
	}

	for Shell in &Catalog.Shells {
		let Key = format!("Shells/{}", Shell.Slug);

		assert!(
			Catalog.Templates.contains_key(&Key),
			"{Key} has an authored template"
		);
	}

	for Key in ["Index", "Profiles", "Flavors", "Shells", "Presets", "Reactor"]
	{
		assert!(
			Catalog.Templates.contains_key(Key),
			"{Key} has an authored template"
		);
	}

	let Index_Template = &Catalog.Templates["Index"];

	assert!(Index_Template.contains("{{Icon}}"));

	assert!(Index_Template.contains("{{Tables}}"));

	assert!(Index_Template.contains("{{ReactorSummary}}"));

	let Profile = Catalog
		.Profiles
		.iter()
		.find(|Each| Each.Name == "debug-bundled")
		.expect("debug-bundled profile");

	let Page = Render::Profile::Fn(&Catalog, Profile).expect("profile page");

	assert!(Page.contains("## When to use this build"));

	assert!(!Page.contains("{{"));
}

#[test]
fn unknown_template_variable_is_refused() {
	let Values: BBTreeMap<String, String> = BBTreeMap::new();

	assert!(
		Text::Resolve::Fn("{{Missing}}", &Values, "Test")
			.expect_err("unknown variable")
			.contains("Missing")
	);
}

#[test]
fn fallback_template_still_renders() {
	let mut Catalog = Catalog::Fn(&root()).expect("manual catalog");

	Catalog.Templates.remove("Profiles/debug-bundled");

	let Profile = Catalog
		.Profiles
		.iter()
		.find(|Each| Each.Name == "debug-bundled")
		.expect("debug-bundled profile");

	let Page =
		Render::Profile::Fn(&Catalog, Profile).expect("fallback profile page");

	assert!(Page.contains("## Build and launch"));

	assert!(!Page.contains("{{"));
}

#[test]
fn fallback_templates_render_every_page_kind() {
	let mut Catalog = Catalog::Fn(&root()).expect("manual catalog");

	for Key in [
		"Index",
		"Profiles",
		"Flavors",
		"Shells",
		"Presets",
		"Flavors/RustOnly",
		"Shells/Mountain",
		"Reactor",
		"Flavors/Reactor",
	] {
		Catalog.Templates.remove(Key);
	}

	assert!(Render::Index::Fn(&Catalog).is_ok());

	assert!(Render::Profiles::Fn(&Catalog).is_ok());

	assert!(Render::Flavors::Fn(&Catalog).is_ok());

	assert!(Render::Shells::Fn(&Catalog).is_ok());

	assert!(Render::Presets::Fn(&Catalog).is_ok());

	assert!(Render::Reactor::Fn(&Catalog).is_ok());

	let Flavor = Catalog
		.Flavors
		.iter()
		.find(|Each| Each.Name == "RustOnly")
		.expect("RustOnly flavor");

	assert!(Render::Flavor::Fn(&Catalog, Flavor).is_ok());

	let Shell = Catalog
		.Shells
		.iter()
		.find(|Each| Each.Name == "Mountain")
		.expect("Mountain shell");

	assert!(Render::Shell::Fn(&Catalog, Shell).is_ok());
}

#[test]
fn reactor_manual_documents_both_cores_and_its_icon() {
	let Catalog = Catalog::Fn(&root()).expect("manual catalog");

	let Icon = Catalog
		.Icons
		.iter()
		.find(|Each| Each.Key == "reactor")
		.expect("reactor icon entry");

	assert_eq!(Icon.Label, "Reactor");

	assert_eq!(Icon.Accent, "#06B6D4");

	assert_eq!(Icon.Source, "Element/Mountain/app-icon-reactor.svg");

	let Flavor = Catalog
		.Flavors
		.iter()
		.find(|Each| Each.Name == "Reactor")
		.expect("reactor flavor entry");

	assert_eq!(Flavor.IconKey, "reactor");

	assert_eq!(Flavor.Overlay.as_deref(), Some(".env.Land.Reactor"));

	assert!(Flavor.Summary.contains("ReactorBackend"));

	let Page = Render::Reactor::Fn(&Catalog).expect("reactor core page");

	assert!(Page.contains("# Reactor and Proactor cores"));

	assert!(Page.contains("Assets/Icons/reactor/icon.png"));

	assert!(Page.contains("app-icon-reactor.svg"));

	assert!(Page.contains("#06B6D4"));

	assert!(Page.contains("ReactorBackend"));

	assert!(Page.contains("CommandRuntime/Proactor"));

	assert!(Page.contains("IPC::CommandRuntime"));

	assert!(Page.contains("spawn_proactor"));

	assert!(Page.contains("--Flavor RustOnly+Reactor"));

	assert!(Page.contains("--Flavor Full+Reactor+Bundled"));

	assert!(Page.contains("web-browser-reactor"));

	assert!(Page.contains("debug-mountain-reactor"));

	assert!(Page.contains("debug-server-node-reactor"));

	assert!(Page.contains("debug-electron-reactor"));

	assert!(Page.contains("debug-bundled-reactor"));

	assert!(Page.contains("debug-embedded-reactor"));

	assert!(Page.contains("debug-minimal-reactor"));

	assert!(Page.contains(
		"Every authored route profile generates two separate builds"
	));

	assert!(Page.contains("--Profile debug-bundled-reactor"));

	assert!(Page.contains("cargo land-check-debug-bundled-reactor"));

	assert!(Page.contains("CargoFeatures=ReactorBackend"));

	assert!(Page.contains("IconVariant=reactor"));

	assert!(Page.contains("cargo land-check-debug-bundled"));

	assert!(Page.contains("Maintain Codegen Profiles --Check"));

	assert!(Page.contains("48 authored route profiles"));

	assert!(Page.contains("Base generated profile"));

	assert!(Page.contains("radius-720"));

	assert!(Page.contains("flat butt caps"));

	assert!(Page.contains("56-unit outline clearance"));

	assert!(Page.contains("knockout mask"));

	assert!(Page.contains("no straight crosshair lines"));

	assert!(Page.contains("CargoFeatures=ReactorBackend"));

	assert!(Page.contains("LAND_REACTOR_BUILD=1"));

	assert!(Page.contains("Flavors/Reactor.md"));

	assert!(Page.lines().take(16).any(|Line| {
		Hosted::Provenance::Match::Fn(Line, Generator_ID, None)
	}));

	assert!(!Page.contains("{{"));

	for Name in ["Default", "RustOnly", "NodeFirst", "Full", "Bundled"] {
		let Base = Catalog
			.Flavors
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("missing base flavor {Name}"));

		let Base_Page = Render::Flavor::Fn(&Catalog, Base)
			.unwrap_or_else(|Cause| panic!("render {Name}: {Cause}"));

		assert!(
			Base_Page.contains("Reactor")
				&& Base_Page.contains("../Reactor.md"),
			"{Name} documents Reactor composition"
		);

		assert!(
			Base_Page.contains(&format!("{Name}+Reactor"))
				|| Base_Page.contains("--Flavor Reactor"),
			"{Name} gives a Reactor-enabled selection"
		);
	}

	let Flavor_Page =
		Render::Flavor::Fn(&Catalog, Flavor).expect("reactor flavor page");

	assert!(Flavor_Page.contains("Reactor and Proactor cores"));

	assert!(Flavor_Page.contains("--Flavor Full+Reactor+Bundled"));

	assert!(Flavor_Page.contains("CargoFeatures=ReactorBackend"));

	assert!(!Flavor_Page.contains("{{"));
}

#[test]
fn metadata_digest_invalidates_manual_pages_and_whole_input() {
	let A = ::Manual::Model::Catalog {
		Profiles: Vec::new(),

		Flavors: Vec::new(),

		Shells: Vec::new(),

		Presets: Vec::new(),

		Icons: Vec::new(),

		Templates: BBTreeMap::new(),

		Metadata_Digest: String::from("a"),
	};

	let mut B = A.clone();

	B.Metadata_Digest = String::from("b");

	let Json = "{}";

	assert_ne!(
		Pages::Input_Digest(&A, Json).expect("digest a"),
		Pages::Input_Digest(&B, Json).expect("digest b")
	);

	let A_Pages = Pages::List(&A, Json).expect("pages a");

	let B_Pages = Pages::List(&B, Json).expect("pages b");

	assert_eq!(A_Pages.len(), B_Pages.len());

	assert!(
		A_Pages
			.iter()
			.zip(B_Pages.iter())
			.all(|(Left, Right)| Left.Digest != Right.Digest)
	);

	assert_eq!(Pages::Page_Count(&A), 7);

	let Real = Catalog::Fn(&root()).expect("manual catalog");

	assert_eq!(
		Real.Metadata_Digest,
		::TemplateCore::Stage::Metadata_Digest(&root())
	);

	let Index = Render::Index::Fn(&Real).expect("manual index");

	assert!(Index.contains("Profiles/README.md"));

	assert!(Index.contains("All build tables"));
}

//! # LibraryMaintain::Test::Icon: the one-SVG variant pipeline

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

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Icon::{Raster, SVG, Set, Variant};

fn source() -> std::path::PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("Mountain")
		.join("app-icon.svg")
}

fn reactor_source() -> std::path::PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("Mountain")
		.join("app-icon-reactor.svg")
}

fn root() -> std::path::PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn flavours_select_distinct_icon_variants() {
	let rust = Variant::IconVariant::Of_Flavors(&[String::from("RustOnly")]);

	let node = Variant::IconVariant::Of_Flavors(&[String::from("NodeFirst")]);

	assert_eq!(rust, Variant::IconVariant::RustOnly);

	assert_eq!(node, Variant::IconVariant::NodeFirst);

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&[String::from("Full")]),
		Variant::IconVariant::Full
	);

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&[
			String::from("Full"),
			String::from("Bundled"),
		]),
		Variant::IconVariant::Bundled
	);

	assert_ne!(rust, node);
}

#[test]
fn one_svg_renders_the_variant_accent() {
	let text = std::fs::read_to_string(source()).expect("app icon source");

	let rust =
		SVG::Render(&text, Variant::IconVariant::RustOnly).expect("rust SVG");

	assert!(rust.contains("#CE422B"));

	assert!(
		SVG::Render(&text, Variant::IconVariant::NodeFirst)
			.expect("node SVG")
			.contains("#68A063")
	);

	assert!(!rust.contains("data-icon-role"));

	assert!(Raster::Tree(&rust).is_ok());
}

#[test]
fn embedded_presets_select_the_embedded_icon_variant() {
	let mut environment = BBTreeMap::new();

	environment.insert(String::from("LandPreset"), String::from("Minimal"));

	assert_eq!(
		Variant::IconVariant::Of_Environment(&environment),
		Variant::IconVariant::Embedded
	);

	environment.insert(String::from("LandPreset"), String::from("Embedded"));

	assert_eq!(
		Variant::IconVariant::Of_Environment(&environment),
		Variant::IconVariant::Embedded
	);

	environment.insert(String::from("LandPreset"), String::from("Bundled"));

	environment.insert(String::from("Pack"), String::from("workbench"));

	assert_eq!(
		Variant::IconVariant::Of_Environment(&environment),
		Variant::IconVariant::Bundled
	);
}

#[test]
fn embedded_mark_is_dark() {
	let text = std::fs::read_to_string(source()).expect("app icon source");

	let embedded = SVG::Render(&text, Variant::IconVariant::Embedded)
		.expect("embedded SVG");

	let bundled =
		SVG::Render(&text, Variant::IconVariant::Bundled).expect("bundled SVG");

	assert!(embedded.contains("fill=\"#111111\""));

	assert!(embedded.contains("fill-opacity=\"1\""));

	assert!(bundled.contains("fill=\"#151515\""));

	assert!(bundled.contains("fill-opacity=\"0.21\""));

	assert!(!embedded.contains("data-icon-role"));
}

#[test]
fn generation_is_deterministic_and_variant_specific() {
	let rust = TestSupport::Scratch::Dir::Fn("land-icon-rust", "out");

	let node = TestSupport::Scratch::Dir::Fn("land-icon-node", "out");

	let first = Set::Generate(
		&source(),
		Variant::IconVariant::RustOnly,
		&rust,
		"Target/Icon/rustonly",
		Set::Mode::Write,
	)
	.expect("rust set");

	assert!(
		first
			.Set
			.Bundle
			.contains(&String::from("Target/Icon/rustonly/32x32.png"))
	);

	assert_eq!(first.Set.Tray, "Target/Icon/rustonly/icon.png");

	for name in &first.Set.Files {
		assert!(rust.join(name).is_file(), "missing generated file {name}");
	}

	assert!(
		Set::Generate(
			&source(),
			Variant::IconVariant::RustOnly,
			&rust,
			"Target/Icon/rustonly",
			Set::Mode::Write,
		)
		.expect("repeat set")
		.Changed
		.is_empty()
	);

	assert!(
		Set::Generate(
			&source(),
			Variant::IconVariant::RustOnly,
			&rust,
			"Target/Icon/rustonly",
			Set::Mode::Check,
		)
		.expect("check set")
		.Changed
		.is_empty()
	);

	let _ = Set::Generate(
		&source(),
		Variant::IconVariant::NodeFirst,
		&node,
		"Target/Icon/nodefirst",
		Set::Mode::Write,
	)
	.expect("node set");

	assert_ne!(
		std::fs::read(rust.join("icon.png")).expect("rust PNG"),
		std::fs::read(node.join("icon.png")).expect("node PNG")
	);

	let _ = std::fs::remove_dir_all(&rust);

	let _ = std::fs::remove_dir_all(&node);
}

#[test]
fn reactor_flavours_and_features_select_the_reactor_icon() {
	assert_eq!(
		Variant::IconVariant::From_Key("Reactor"),
		Some(Variant::IconVariant::Reactor)
	);

	assert_eq!(Variant::IconVariant::Reactor.Key(), "reactor");

	assert_eq!(Variant::IconVariant::Reactor.Label(), "Reactor");

	assert_eq!(Variant::IconVariant::Reactor.Accent(), "#06B6D4");

	assert_eq!(
		Variant::IconVariant::Reactor.Source_File(),
		"app-icon-reactor.svg"
	);

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&[
			String::from("Full"),
			String::from("Reactor"),
			String::from("Bundled"),
		]),
		Variant::IconVariant::Reactor
	);

	for features in [
		"ReactorBackend",
		"ReactorCommands",
		"ReactorBuild",
		"RestReactorBuild",
		"ReactorBackend,DebugREPL",
		"ReactorBestEffort + ReactorRPC",
		"ProactorOperations",
	] {
		assert_eq!(
			Variant::IconVariant::Of_Features(features),
			Some(Variant::IconVariant::Reactor),
			"{features} selects Reactor"
		);
	}

	assert_eq!(
		Variant::IconVariant::Of_Features("RouteWindow,DevLog"),
		None,
		"unrelated features do not select Reactor"
	);

	let mut environment = BBTreeMap::new();

	environment
		.insert(String::from("CargoFeatures"), String::from("ReactorBackend"));

	environment.insert(String::from("IconVariant"), String::from("bundled"));

	assert_eq!(
		Variant::IconVariant::Of_Environment(&environment),
		Variant::IconVariant::Reactor,
		"Reactor features win over a tier or packaging icon"
	);

	environment.clear();

	environment.insert(String::from("IconVariant"), String::from("Reactor"));

	assert_eq!(
		Variant::IconVariant::Of_Environment(&environment),
		Variant::IconVariant::Reactor
	);

	environment.clear();

	environment.insert(String::from("LAND_REACTOR_BUILD"), String::from("1"));

	environment.insert(String::from("Pack"), String::from("workbench"));

	assert_eq!(
		Variant::IconVariant::Of_Environment(&environment),
		Variant::IconVariant::Bundled,
		"the cache/timing switch alone does not relabel the build"
	);
}

#[test]
fn reactor_svg_renders_the_reticle_and_mark_roles() {
	let text =
		std::fs::read_to_string(reactor_source()).expect("reactor icon source");

	assert!(text.contains("data-icon-role=\"accent-stroke\""));

	let svg =
		SVG::Render(&text, Variant::IconVariant::Reactor).expect("reactor SVG");

	assert_eq!(text.matches("<path").count(), 3, "exactly three arcs");

	assert_eq!(svg.matches("A720 720").count(), 3, "three radius-720 arcs");

	assert_eq!(svg.matches("<path").count(), 3, "no straight crosshair lines");

	assert!(!svg.contains("<line"));

	assert!(
		text.find("data-icon-role=\"accent-stroke\"")
			< text.find("data-icon-role=\"accent\"")
	);

	assert!(svg.contains("mask=\"url(#reactor-outline)\""));

	assert_eq!(
		text.matches(
			"x=\"-56\" y=\"-56\" width=\"1117.28\" height=\"732.771\" rx=\"147.3889\""
		)
		.count(),
		2,
		"both rectangles knock out a 56-unit outline clearance"
	);

	assert!(svg.contains("stroke-linecap=\"butt\""));

	assert!(!svg.contains("stroke-linecap=\"round\""));

	assert!(!text.contains("scale(0.6)"), "rectangles keep template scale");

	assert!(text.contains("matrix(-0.93358 0.358368 0 1 940 141)"));

	assert!(text.contains("matrix(-0.93358 0.358368 0 1 1880 758.963)"));

	assert!(svg.contains("stroke=\"#06B6D4\""));

	assert!(svg.contains("fill=\"#06B6D4\""));

	assert!(svg.contains("fill=\"#151515\""));

	assert!(svg.contains("fill-opacity=\"0.21\""));

	assert!(svg.contains("stroke-opacity=\"0.8\""));

	assert!(!svg.contains("data-icon-role"));

	assert!(Raster::Tree(&svg).is_ok());
}

#[test]
fn reactor_composes_with_every_base_variant() {
	let flavors = |names: &[&str]| -> Vec<String> {
		names.iter().map(|each| (*each).to_string()).collect()
	};

	for combo in [
		&["Reactor"][..],
		&["RustOnly", "Reactor"][..],
		&["NodeFirst", "Reactor"][..],
		&["Full", "Reactor"][..],
		&["Bundled", "Reactor"][..],
		&["RustOnly", "Bundled", "Reactor"][..],
		&["Full", "Reactor", "Bundled"][..],
	] {
		assert_eq!(
			Variant::IconVariant::Of_Flavors(&flavors(combo)),
			Variant::IconVariant::Reactor,
			"{combo:?} resolves Reactor"
		);
	}

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&flavors(&[])),
		Variant::IconVariant::Default
	);

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&flavors(&["RustOnly"])),
		Variant::IconVariant::RustOnly
	);

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&flavors(&["NodeFirst"])),
		Variant::IconVariant::NodeFirst
	);

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&flavors(&["Full"])),
		Variant::IconVariant::Full
	);

	assert_eq!(
		Variant::IconVariant::Of_Flavors(&flavors(&["Full", "Bundled"])),
		Variant::IconVariant::Bundled
	);

	let mut environment = BBTreeMap::new();

	for (key, value) in [
		("LandPreset", "Embedded"),
		("LandPreset", "Minimal"),
		("Pack", "workbench"),
		("Variant", "Bundled/Workbench"),
		("Variant", "Node"),
		("Variant", "Browser"),
		("Variant", "Electron"),
		("Variant", "Mountain"),
	] {
		environment.clear();

		environment.insert(key.to_string(), value.to_string());

		environment.insert(
			String::from("CargoFeatures"),
			String::from("ReactorBackend"),
		);

		assert_eq!(
			Variant::IconVariant::Of_Environment(&environment),
			Variant::IconVariant::Reactor,
			"{key}={value} with Reactor features resolves Reactor"
		);
	}

	for key in
		["default", "rustonly", "nodefirst", "full", "bundled", "embedded"]
	{
		environment.clear();

		environment.insert(String::from("IconVariant"), key.to_string());

		environment.insert(
			String::from("CargoFeatures"),
			String::from("ReactorCommands"),
		);

		assert_eq!(
			Variant::IconVariant::Of_Environment(&environment),
			Variant::IconVariant::Reactor,
			"IconVariant={key} with a Reactor gate still resolves Reactor"
		);
	}
}

#[test]
fn reactor_generation_uses_the_reticle_source() {
	let reactor = TestSupport::Scratch::Dir::Fn("land-icon-reactor", "out");

	let wrong_source =
		TestSupport::Scratch::Dir::Fn("land-icon-reactor-wrong-source", "out");

	let report = ::Icon::Fn::Ensure(
		&root(),
		Variant::IconVariant::Reactor,
		&reactor,
		"Target/Icon/reactor",
		Set::Mode::Write,
	)
	.expect("reactor set");

	assert_eq!(report.Set.Tray, "Target/Icon/reactor/icon.png");

	assert!(report.Changed.contains(&String::from("icon.png")));

	Set::Generate(
		&source(),
		Variant::IconVariant::Reactor,
		&wrong_source,
		"Target/Icon/reactor",
		Set::Mode::Write,
	)
	.expect("template source with reactor recipe");

	assert_ne!(
		std::fs::read(reactor.join("icon.png")).expect("reactor PNG"),
		std::fs::read(wrong_source.join("icon.png")).expect("template PNG"),
		"Ensure must render the reactor source, not the shared template"
	);

	let _ = std::fs::remove_dir_all(&reactor);

	let _ = std::fs::remove_dir_all(&wrong_source);
}

#[test]
fn workbench_icon_uses_the_variant_recipe() {
	let root = root();

	let rust = ::Icon::Workbench::Render(&root, Variant::IconVariant::RustOnly)
		.expect("rust workbench SVG");

	assert!(rust.contains("#CE422B"));

	assert!(!rust.contains("data-icon-role"));

	let reactor =
		::Icon::Workbench::Render(&root, Variant::IconVariant::Reactor)
			.expect("reactor workbench SVG");

	assert!(reactor.contains("#06B6D4"));

	assert!(reactor.contains("A720 720"));

	assert!(!reactor.contains("data-icon-role"));
}

#[test]
fn workbench_icons_keep_the_svg_namespace_and_theme_titlebar_plates() {
	let root = root();

	assert!(
		::Icon::Workbench::Render(&root, Variant::IconVariant::RustOnly,)
			.expect("rust workbench SVG")
			.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
		"the standalone product logo is a namespaced SVG document"
	);

	let dark = ::Icon::Workbench::Render_Titlebar(
		&root,
		Variant::IconVariant::RustOnly,
		::Icon::Workbench::Theme::Dark,
	)
	.expect("dark titlebar SVG");

	assert!(dark.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));

	assert!(dark.contains("viewBox=\"0 0 64 64\""));

	assert!(dark.contains("rx=\"15\" fill=\"#FFFFFF\""));

	assert!(dark.contains("fill=\"#CE422B\""));

	assert!(dark.contains("fill=\"#151515\""));

	assert!(dark.contains("fill-opacity=\"1\""));

	assert!(dark.contains("translate(12 12) scale("));

	assert!(!dark.contains("data-icon-role"));

	let light = ::Icon::Workbench::Render_Titlebar(
		&root,
		Variant::IconVariant::RustOnly,
		::Icon::Workbench::Theme::Light,
	)
	.expect("light titlebar SVG");

	assert!(light.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));

	assert!(light.contains("rx=\"15\" fill=\"#000000\""));

	assert!(light.contains("fill=\"#CE422B\""));

	assert!(light.contains("fill=\"#FFFFFF\""));

	assert!(light.contains("fill-opacity=\"1\""));

	assert!(!light.contains("data-icon-role"));

	let default_light = ::Icon::Workbench::Render_Titlebar(
		&root,
		Variant::IconVariant::Default,
		::Icon::Workbench::Theme::Light,
	)
	.expect("default light titlebar SVG");

	assert!(
		!default_light.contains("#151515"),
		"the Default variant's dark accent falls back to white on the black plate"
	);

	assert!(default_light.contains("fill=\"#FFFFFF\""));

	let reactor = ::Icon::Workbench::Render_Titlebar(
		&root,
		Variant::IconVariant::Reactor,
		::Icon::Workbench::Theme::Dark,
	)
	.expect("reactor titlebar SVG");

	assert!(reactor.contains("A720 720"));

	assert!(reactor.contains("#06B6D4"));

	assert!(!reactor.contains("data-icon-role"));

	assert!(::Icon::Raster::Tree(&dark).is_ok());

	assert!(::Icon::Raster::Tree(&light).is_ok());
}

#[test]
fn workbench_icon_overlays_the_build_owned_copies() {
	let sandbox = TestSupport::Scratch::Dir::Fn("land-workbench-icon", "tree");

	let mountain = sandbox.join("Element/Mountain");

	std::fs::create_dir_all(&mountain).expect("mountain dir");

	std::fs::copy(source(), mountain.join("app-icon.svg"))
		.expect("copy icon source");

	let rest_media = sandbox.join(
		"Element/Rest/Target/Microsoft/VSCode/out/vs/workbench/browser/media",
	);

	let frontend_media = sandbox.join(
		"Element/Mountain/Target/frontend/Static/Application/vs/workbench/browser/media",
	);

	// A non-Electron bundle variant materialized under `RestBundle/<variant>/`
	// is refreshed too, not only the `RestBundle/electron` copy.
	let sessions_media = sandbox.join(
		"Element/Mountain/Target/frontend/RestBundle/sessions/vs/workbench/browser/media",
	);

	std::fs::create_dir_all(&rest_media).expect("rest media dir");

	std::fs::create_dir_all(&frontend_media).expect("frontend media dir");

	std::fs::create_dir_all(&sessions_media)
		.expect("sessions bundle media dir");

	std::fs::write(rest_media.join("code-icon.svg"), "<svg id=\"upstream\"/>")
		.expect("rest upstream");

	std::fs::write(
		frontend_media.join("code-icon.svg"),
		"<svg id=\"upstream\"/>",
	)
	.expect("frontend upstream");

	std::fs::write(
		sessions_media.join("code-icon.svg"),
		"<svg id=\"upstream\"/>",
	)
	.expect("sessions bundle upstream");

	let expected =
		::Icon::Workbench::Render(&sandbox, Variant::IconVariant::RustOnly)
			.expect("rust workbench SVG");

	assert_eq!(
		::Icon::Workbench::Publish(&sandbox, Variant::IconVariant::RustOnly,)
			.expect("publish workbench icon")
			.len(),
		12,
		"three assets across the prepared, Rest tree, frontend and sessions bundle copies"
	);

	assert_eq!(
		std::fs::read_to_string(rest_media.join("code-icon.svg"))
			.expect("rest icon readable"),
		expected
	);

	assert_eq!(
		std::fs::read_to_string(frontend_media.join("code-icon.svg"))
			.expect("frontend icon readable"),
		expected
	);

	assert_eq!(
		std::fs::read_to_string(sessions_media.join("code-icon.svg"))
			.expect("sessions bundle icon readable"),
		expected
	);

	assert_eq!(
		std::fs::read_to_string(
			sandbox.join("Element/Rest/Target/Icon/code-icon.svg")
		)
		.expect("prepared icon readable"),
		expected
	);

	for (Name, Theme) in [
		("titlebar-application-icon-dark.svg", ::Icon::Workbench::Theme::Dark),
		(
			"titlebar-application-icon-light.svg",
			::Icon::Workbench::Theme::Light,
		),
	] {
		let Expected = ::Icon::Workbench::Render_Titlebar(
			&sandbox,
			Variant::IconVariant::RustOnly,
			Theme,
		)
		.expect("titlebar SVG");

		for Media in [&rest_media, &frontend_media, &sessions_media] {
			assert_eq!(
				std::fs::read_to_string(Media.join(Name))
					.expect("titlebar icon readable"),
				Expected,
				"{Name} refreshed under {}",
				Media.display()
			);
		}

		assert_eq!(
			std::fs::read_to_string(
				sandbox.join("Element/Rest/Target/Icon").join(Name)
			)
			.expect("prepared titlebar icon readable"),
			Expected
		);
	}

	assert!(
		::Icon::Workbench::Publish(&sandbox, Variant::IconVariant::RustOnly,)
			.expect("repeat publish")
			.is_empty(),
		"a repeat publish is a write-if-changed no-op"
	);

	let _ = std::fs::remove_dir_all(&sandbox);
}

#[test]
fn generated_profile_descriptors_supply_the_icon_variant() {
	use LibraryMaintain::Build::Resolution::Profile_Descriptor;

	assert_eq!(
		Profile_Descriptor::Icon_Of_Profile("debug-embedded")
			.and_then(Variant::IconVariant::From_Key),
		Some(Variant::IconVariant::Embedded),
		"a Minimal/Embedded profile descriptor owns the embedded icon"
	);

	assert_eq!(
		Profile_Descriptor::Icon_Of_Profile("debug-bundled-reactor")
			.and_then(Variant::IconVariant::From_Key),
		Some(Variant::IconVariant::Reactor),
		"a -reactor profile descriptor owns the reactor icon"
	);

	assert_eq!(
		Profile_Descriptor::Icon_Of_Profile("web-browser")
			.and_then(Variant::IconVariant::From_Key),
		Some(Variant::IconVariant::Default)
	);

	assert_eq!(
		Profile_Descriptor::Icon_Of_Profile("no-such-profile")
			.and_then(Variant::IconVariant::From_Key),
		None
	);

	for Descriptor in Profile_Descriptor::All() {
		let Icon = Profile_Descriptor::Icon_Of_Profile(Descriptor.Name)
			.and_then(Variant::IconVariant::From_Key)
			.unwrap_or_else(|| {
				panic!("profile {} has no icon", Descriptor.Name)
			});

		assert_eq!(
			Icon.Key(),
			Descriptor.Icon,
			"profile {} descriptor icon key",
			Descriptor.Name
		);

		let mut Environment = BBTreeMap::new();

		Environment
			.insert(String::from("IconVariant"), Descriptor.Icon.to_string());

		Environment.insert(
			String::from("CargoFeatures"),
			Descriptor.Features.join(","),
		);

		Environment
			.insert(String::from("LandPreset"), Descriptor.Preset.to_string());

		Environment
			.insert(String::from("Variant"), Descriptor.Variant.to_string());

		Environment.insert(String::from("Pack"), Descriptor.Pack.to_string());

		assert_eq!(
			Variant::IconVariant::Of_Environment(&Environment),
			Icon,
			"profile {} environment resolution agrees with its descriptor",
			Descriptor.Name
		);
	}
}

#[test]
fn resolved_profile_icon_uses_the_descriptor_not_the_flavor() {
	use LibraryMaintain::Build::Resolution::Variant::Resolution::Resolve::Fn as Resolve;

	let root = root();

	assert_eq!(
		Resolve(&root, None, None, Some("debug-embedded"))
			.expect("resolve debug-embedded")
			.Environment
			.get("IconVariant")
			.map(String::as_str),
		Some("embedded"),
		"a generated Embedded profile overrides the default shell flavor icon"
	);

	assert_eq!(
		Resolve(&root, None, None, Some("debug-bundled-reactor"))
			.expect("resolve debug-bundled-reactor")
			.Environment
			.get("IconVariant")
			.map(String::as_str),
		Some("reactor")
	);

	assert_eq!(
		Resolve(&root, None, None, Some("web-browser"))
			.expect("resolve web-browser")
			.Environment
			.get("IconVariant")
			.map(String::as_str),
		Some("default")
	);

	assert_eq!(
		Resolve(
			&root,
			Some("Mountain"),
			Some("RustOnly"),
			Some("custom-profile"),
		)
		.expect("resolve custom profile")
		.Environment
		.get("IconVariant")
		.map(String::as_str),
		Some("rustonly"),
		"a custom profile without a descriptor keeps the flavor-overlay icon"
	);
}

#[test]
fn release_profiles_use_the_descriptor_over_the_name_heuristic() {
	use LibraryMaintain::Build::Resolution::Profile_Descriptor;

	let mut Environment = BBTreeMap::new();

	// These generated release profiles do not start with production/release;
	// the descriptor is the authority, even when NODE_ENV says otherwise.
	for Name in [
		"web-browser",
		"web-browser-reactor",
		"oxc-bundle",
		"oxc-bundle-reactor",
	] {
		Environment
			.insert(String::from("NODE_ENV"), String::from("development"));

		assert!(
			Profile_Descriptor::Is_Release(Name, &Environment),
			"{Name} is a release profile per its generated descriptor"
		);

		Environment.insert(String::from("LandBundleProfile"), Name.to_string());

		assert!(
			Profile_Descriptor::Environment_Is_Release(&Environment),
			"{Name} resolved environment is release"
		);
	}

	Environment.insert(String::from("NODE_ENV"), String::from("production"));

	assert!(
		!Profile_Descriptor::Is_Release("debug-bundled", &Environment),
		"a generated dev profile stays debug even with NODE_ENV=production"
	);

	assert!(
		Profile_Descriptor::Is_Release("production", &Environment),
		"a generated production profile is release"
	);

	// Custom profiles without a descriptor keep the name/NODE_ENV fallback.
	assert!(Profile_Descriptor::Is_Release("my-release", &BBTreeMap::new()));

	assert!(Profile_Descriptor::Is_Release("custom", &Environment));

	assert!(!Profile_Descriptor::Is_Release("custom", &BBTreeMap::new()));
}

#[test]
fn icon_variant_table_covers_every_metadata_field() {
	let Expected = [
		(
			Variant::IconVariant::Default,
			"default",
			"Default",
			"#151515",
			"app-icon.svg",
		),
		(
			Variant::IconVariant::RustOnly,
			"rustonly",
			"RustOnly",
			"#CE422B",
			"app-icon.svg",
		),
		(
			Variant::IconVariant::NodeFirst,
			"nodefirst",
			"NodeFirst",
			"#68A063",
			"app-icon.svg",
		),
		(
			Variant::IconVariant::Full,
			"full",
			"Full",
			"#3178C6",
			"app-icon.svg",
		),
		(
			Variant::IconVariant::Bundled,
			"bundled",
			"Bundled",
			"#8B5CF6",
			"app-icon.svg",
		),
		(
			Variant::IconVariant::Embedded,
			"embedded",
			"Embedded",
			"#8B5CF6",
			"app-icon.svg",
		),
		(
			Variant::IconVariant::Reactor,
			"reactor",
			"Reactor",
			"#06B6D4",
			"app-icon-reactor.svg",
		),
	];

	assert_eq!(Variant::IconVariant::All.len(), Expected.len());

	for (Each, Key, Label, Accent, Source) in Expected {
		assert_eq!(Each.Key(), Key);

		assert_eq!(Each.Label(), Label);

		assert_eq!(Each.Accent(), Accent);

		assert_eq!(Each.Source_File(), Source);

		assert_eq!(Variant::IconVariant::From_Key(Key), Some(Each));

		assert_eq!(
			Variant::IconVariant::From_Key(&Key.to_ascii_uppercase()),
			Some(Each),
			"key lookup is case-insensitive for {Key}"
		);
	}

	assert_eq!(
		Variant::IconVariant::All
			.iter()
			.map(|Each| Each.Key())
			.collect::<Vec<_>>(),
		vec![
			"default",
			"rustonly",
			"nodefirst",
			"full",
			"bundled",
			"embedded",
			"reactor"
		]
	);

	assert_eq!(Variant::IconVariant::From_Key("unknown"), None);

	assert_eq!(Variant::IconVariant::From_Key(""), None);

	assert_eq!(Variant::IconVariant::Embedded.Mark_Fill(), "#111111");

	assert_eq!(Variant::IconVariant::Embedded.Mark_Opacity(), "1");

	for Each in Variant::IconVariant::All
		.iter()
		.filter(|Each| **Each != Variant::IconVariant::Embedded)
	{
		assert_eq!(Each.Mark_Fill(), "#151515");

		assert_eq!(Each.Mark_Opacity(), "0.21");
	}
}

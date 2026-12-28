//! # LibraryMaintain::Test::Icon: the one-SVG variant pipeline

use std::path::Path;

use LibraryMaintain::Icon::{Raster, SVG, Set, Variant};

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

fn root() -> std::path::PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn flavours_select_distinct_icon_variants() {

	let rust = Variant::Enum::Of_Flavors(&[String::from("RustOnly")]);

	let node = Variant::Enum::Of_Flavors(&[String::from("NodeFirst")]);

	assert_eq!(rust, Variant::Enum::RustOnly);

	assert_eq!(node, Variant::Enum::NodeFirst);

	assert_eq!(
		Variant::Enum::Of_Flavors(&[String::from("Full")]),

		Variant::Enum::Full
	);

	assert_eq!(
		Variant::Enum::Of_Flavors(&[
			String::from("Full"),

			String::from("Bundled"),
		]),

		Variant::Enum::Bundled
	);

	assert_ne!(rust, node);
}

#[test]
fn one_svg_renders_the_variant_accent() {

	let text = std::fs::read_to_string(source()).expect("app icon source");

	let rust = SVG::Render(&text, Variant::Enum::RustOnly).expect("rust SVG");

	assert!(rust.contains("#CE422B"));

	assert!(
		SVG::Render(&text, Variant::Enum::NodeFirst)
			.expect("node SVG")
			.contains("#68A063")
	);

	assert!(!rust.contains("data-icon-role"));

	assert!(Raster::Tree(&rust).is_ok());
}

#[test]
fn embedded_presets_select_the_embedded_icon_variant() {

	let mut environment = std::collections::HashMap::new();

	environment.insert(String::from("LandPreset"), String::from("Minimal"));

	assert_eq!(
		Variant::Enum::Of_Environment(&environment),

		Variant::Enum::Embedded
	);

	environment.insert(String::from("LandPreset"), String::from("Embedded"));

	assert_eq!(
		Variant::Enum::Of_Environment(&environment),

		Variant::Enum::Embedded
	);

	environment.insert(String::from("LandPreset"), String::from("Bundled"));

	environment.insert(String::from("Pack"), String::from("workbench"));

	assert_eq!(
		Variant::Enum::Of_Environment(&environment),

		Variant::Enum::Bundled
	);
}

#[test]
fn embedded_mark_is_dark() {

	let text = std::fs::read_to_string(source()).expect("app icon source");

	let embedded =
		SVG::Render(&text, Variant::Enum::Embedded).expect("embedded SVG");

	let bundled =
		SVG::Render(&text, Variant::Enum::Bundled).expect("bundled SVG");

	assert!(embedded.contains("fill=\"#111111\""));

	assert!(embedded.contains("fill-opacity=\"1\""));

	assert!(bundled.contains("fill=\"#151515\""));

	assert!(bundled.contains("fill-opacity=\"0.21\""));

	assert!(!embedded.contains("data-icon-role"));
}

#[test]
fn generation_is_deterministic_and_variant_specific() {

	let rust = std::env::temp_dir()
		.join(format!("land-icon-rust-{}", std::process::id()));

	let node = std::env::temp_dir()
		.join(format!("land-icon-node-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&rust);

	let _ = std::fs::remove_dir_all(&node);

	let first = Set::Generate(
		&source(),

		Variant::Enum::RustOnly,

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

			Variant::Enum::RustOnly,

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

			Variant::Enum::RustOnly,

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

		Variant::Enum::NodeFirst,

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
		Variant::Enum::From_Key("Reactor"),

		Some(Variant::Enum::Reactor)
	);

	assert_eq!(Variant::Enum::Reactor.Key(), "reactor");

	assert_eq!(Variant::Enum::Reactor.Label(), "Reactor");

	assert_eq!(Variant::Enum::Reactor.Accent(), "#06B6D4");

	assert_eq!(Variant::Enum::Reactor.Source_File(), "app-icon-reactor.svg");

	assert_eq!(
		Variant::Enum::Of_Flavors(&[
			String::from("Full"),

			String::from("Reactor"),

			String::from("Bundled"),
		]),

		Variant::Enum::Reactor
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
			Variant::Enum::Of_Features(features),

			Some(Variant::Enum::Reactor),

			"{features} selects Reactor"
		);
	}

	assert_eq!(
		Variant::Enum::Of_Features("RouteWindow,DevLog"),

		None,

		"unrelated features do not select Reactor"
	);

	let mut environment = std::collections::HashMap::new();

	environment
		.insert(String::from("CargoFeatures"), String::from("ReactorBackend"));

	environment.insert(String::from("IconVariant"), String::from("bundled"));

	assert_eq!(
		Variant::Enum::Of_Environment(&environment),

		Variant::Enum::Reactor,

		"Reactor features win over a tier or packaging icon"
	);

	environment.clear();

	environment.insert(String::from("IconVariant"), String::from("Reactor"));

	assert_eq!(
		Variant::Enum::Of_Environment(&environment),

		Variant::Enum::Reactor
	);

	environment.clear();

	environment.insert(String::from("LAND_REACTOR_BUILD"), String::from("1"));

	environment.insert(String::from("Pack"), String::from("workbench"));

	assert_eq!(
		Variant::Enum::Of_Environment(&environment),

		Variant::Enum::Bundled,

		"the cache/timing switch alone does not relabel the build"
	);
}

#[test]
fn reactor_svg_renders_the_reticle_and_mark_roles() {

	let text =
		std::fs::read_to_string(reactor_source()).expect("reactor icon source");

	assert!(text.contains("data-icon-role=\"accent-stroke\""));

	let svg = SVG::Render(&text, Variant::Enum::Reactor).expect("reactor SVG");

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

	let flavors = |names:&[&str]| -> Vec<String> {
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
			Variant::Enum::Of_Flavors(&flavors(combo)),

			Variant::Enum::Reactor,

			"{combo:?} resolves Reactor"
		);
	}

	assert_eq!(
		Variant::Enum::Of_Flavors(&flavors(&[])),

		Variant::Enum::Default
	);

	assert_eq!(
		Variant::Enum::Of_Flavors(&flavors(&["RustOnly"])),

		Variant::Enum::RustOnly
	);

	assert_eq!(
		Variant::Enum::Of_Flavors(&flavors(&["NodeFirst"])),

		Variant::Enum::NodeFirst
	);

	assert_eq!(
		Variant::Enum::Of_Flavors(&flavors(&["Full"])),

		Variant::Enum::Full
	);

	assert_eq!(
		Variant::Enum::Of_Flavors(&flavors(&["Full", "Bundled"])),

		Variant::Enum::Bundled
	);

	let mut environment = std::collections::HashMap::new();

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
			Variant::Enum::Of_Environment(&environment),

			Variant::Enum::Reactor,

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
			Variant::Enum::Of_Environment(&environment),

			Variant::Enum::Reactor,

			"IconVariant={key} with a Reactor gate still resolves Reactor"
		);
	}
}

#[test]
fn reactor_generation_uses_the_reticle_source() {

	let reactor = std::env::temp_dir()
		.join(format!("land-icon-reactor-{}", std::process::id()));

	let wrong_source = std::env::temp_dir()
		.join(format!("land-icon-reactor-wrong-source-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&reactor);

	let _ = std::fs::remove_dir_all(&wrong_source);

	let report = LibraryMaintain::Icon::Fn::Ensure(
		&root(),

		Variant::Enum::Reactor,

		&reactor,

		"Target/Icon/reactor",

		Set::Mode::Write,
	)
	.expect("reactor set");

	assert_eq!(report.Set.Tray, "Target/Icon/reactor/icon.png");

	assert!(report.Changed.contains(&String::from("icon.png")));

	Set::Generate(
		&source(),

		Variant::Enum::Reactor,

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

	let rust = LibraryMaintain::Icon::Workbench::Render(
		&root,

		Variant::Enum::RustOnly,
	)
	.expect("rust workbench SVG");

	assert!(rust.contains("#CE422B"));

	assert!(!rust.contains("data-icon-role"));

	let reactor =
		LibraryMaintain::Icon::Workbench::Render(&root, Variant::Enum::Reactor)
			.expect("reactor workbench SVG");

	assert!(reactor.contains("#06B6D4"));

	assert!(reactor.contains("A720 720"));

	assert!(!reactor.contains("data-icon-role"));
}

#[test]
fn workbench_icons_keep_the_svg_namespace_and_theme_titlebar_plates() {

	let root = root();

	let logo = LibraryMaintain::Icon::Workbench::Render(
		&root,

		Variant::Enum::RustOnly,
	)
	.expect("rust workbench SVG");

	assert!(
		logo.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),

		"the standalone product logo is a namespaced SVG document"
	);

	let dark = LibraryMaintain::Icon::Workbench::Render_Titlebar(
		&root,

		Variant::Enum::RustOnly,

		LibraryMaintain::Icon::Workbench::Theme::Dark,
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

	let light = LibraryMaintain::Icon::Workbench::Render_Titlebar(
		&root,

		Variant::Enum::RustOnly,

		LibraryMaintain::Icon::Workbench::Theme::Light,
	)
	.expect("light titlebar SVG");

	assert!(light.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));

	assert!(light.contains("rx=\"15\" fill=\"#000000\""));

	assert!(light.contains("fill=\"#CE422B\""));

	assert!(light.contains("fill=\"#FFFFFF\""));

	assert!(light.contains("fill-opacity=\"1\""));

	assert!(!light.contains("data-icon-role"));

	let default_light = LibraryMaintain::Icon::Workbench::Render_Titlebar(
		&root,

		Variant::Enum::Default,

		LibraryMaintain::Icon::Workbench::Theme::Light,
	)
	.expect("default light titlebar SVG");

	assert!(
		!default_light.contains("#151515"),

		"the Default variant's dark accent falls back to white on the black plate"
	);

	assert!(default_light.contains("fill=\"#FFFFFF\""));

	let reactor = LibraryMaintain::Icon::Workbench::Render_Titlebar(
		&root,

		Variant::Enum::Reactor,

		LibraryMaintain::Icon::Workbench::Theme::Dark,
	)
	.expect("reactor titlebar SVG");

	assert!(reactor.contains("A720 720"));

	assert!(reactor.contains("#06B6D4"));

	assert!(!reactor.contains("data-icon-role"));

	assert!(LibraryMaintain::Icon::Raster::Tree(&dark).is_ok());

	assert!(LibraryMaintain::Icon::Raster::Tree(&light).is_ok());
}

#[test]
fn workbench_icon_overlays_the_build_owned_copies() {

	let sandbox = std::env::temp_dir()
		.join(format!("land-workbench-icon-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&sandbox);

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

	let expected = LibraryMaintain::Icon::Workbench::Render(
		&sandbox,

		Variant::Enum::RustOnly,
	)
	.expect("rust workbench SVG");

	let written = LibraryMaintain::Icon::Workbench::Publish(
		&sandbox,

		Variant::Enum::RustOnly,
	)
	.expect("publish workbench icon");

	assert_eq!(
		written.len(),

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
		(
			"titlebar-application-icon-dark.svg",

			LibraryMaintain::Icon::Workbench::Theme::Dark,
		),

		(
			"titlebar-application-icon-light.svg",

			LibraryMaintain::Icon::Workbench::Theme::Light,
		),
	] {
		let Expected = LibraryMaintain::Icon::Workbench::Render_Titlebar(
			&sandbox,

			Variant::Enum::RustOnly,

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
		LibraryMaintain::Icon::Workbench::Publish(
			&sandbox,

			Variant::Enum::RustOnly,
		)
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
		Variant::Enum::Of_Profile("debug-embedded"),

		Some(Variant::Enum::Embedded),

		"a Minimal/Embedded profile descriptor owns the embedded icon"
	);

	assert_eq!(
		Variant::Enum::Of_Profile("debug-bundled-reactor"),

		Some(Variant::Enum::Reactor),

		"a -reactor profile descriptor owns the reactor icon"
	);

	assert_eq!(
		Variant::Enum::Of_Profile("web-browser"),

		Some(Variant::Enum::Default)
	);

	assert_eq!(Variant::Enum::Of_Profile("no-such-profile"), None);

	for Descriptor in Profile_Descriptor::All() {
		let Icon =
			Variant::Enum::Of_Profile(Descriptor.Name).unwrap_or_else(|| {
				panic!("profile {} has no icon", Descriptor.Name)
			});

		assert_eq!(
			Icon.Key(),

			Descriptor.Icon,

			"profile {} descriptor icon key",

			Descriptor.Name
		);

		let mut Environment = std::collections::HashMap::new();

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
			Variant::Enum::Of_Environment(&Environment),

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

	let embedded = Resolve(&root, None, None, Some("debug-embedded"))
		.expect("resolve debug-embedded");

	assert_eq!(
		embedded.Environment.get("IconVariant").map(String::as_str),

		Some("embedded"),

		"a generated Embedded profile overrides the default shell flavor icon"
	);

	let reactor = Resolve(&root, None, None, Some("debug-bundled-reactor"))
		.expect("resolve debug-bundled-reactor");

	assert_eq!(
		reactor.Environment.get("IconVariant").map(String::as_str),

		Some("reactor")
	);

	let browser = Resolve(&root, None, None, Some("web-browser"))
		.expect("resolve web-browser");

	assert_eq!(
		browser.Environment.get("IconVariant").map(String::as_str),

		Some("default")
	);

	let custom = Resolve(
		&root,

		Some("Mountain"),

		Some("RustOnly"),

		Some("custom-profile"),
	)
	.expect("resolve custom profile");

	assert_eq!(
		custom.Environment.get("IconVariant").map(String::as_str),

		Some("rustonly"),

		"a custom profile without a descriptor keeps the flavor-overlay icon"
	);
}

#[test]
fn release_profiles_use_the_descriptor_over_the_name_heuristic() {

	use LibraryMaintain::Build::Resolution::Profile_Descriptor;

	let mut Environment = std::collections::HashMap::new();

	// These generated release profiles do not start with production/release;
	// the descriptor is the authority, even when NODE_ENV says otherwise.
	for Name in [
		"web-browser",

		"web-browser-reactor",

		"oxc-bundle",

		"oxc-bundle-reactor",

		"swc-bundle",

		"swc-bundle-reactor",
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
	assert!(Profile_Descriptor::Is_Release(
		"my-release",

		&std::collections::HashMap::new()
	));

	assert!(Profile_Descriptor::Is_Release("custom", &Environment));

	assert!(!Profile_Descriptor::Is_Release(
		"custom",

		&std::collections::HashMap::new()
	));
}

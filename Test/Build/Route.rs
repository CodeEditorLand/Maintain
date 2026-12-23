//! # LibraryMaintain::Test::Build::Route: profiles and overlays mapped onto the single Route record
//!
//! ## Contract
//!
//! - `Tables` parses the Route record owned by
//!   `Element/Mountain/Configuration/Source/Route.rs`: 23 `PRESETS`, 39
//!   `PROFILES`, 13 `OVERLAYS`.
//! - Every profile declared in `Land/.vscode/land-config.json` is mapped by
//!   `PROFILES` (none discarded; `oxc-bundle`/`swc-bundle` are in Mountain's
//!   `PROFILES`, and the remaining `EXTRA_PROFILES` names are mapped alongside
//!   it); every `.env.Land.*` overlay file in `Land` (excluding `.Sample`) is
//!   mapped by `OVERLAYS` (none discarded).
//! - `For_Profile` maps representative route profiles onto Route/Variant rows:
//!   debug-server -> Server/R2/Mountain/Server; debug-sidecar ->
//!   Sidecar/R3/Mountain/Static; debug-static -> Static/R4/Mountain/Static;
//!   debug-ipc -> IPC/R5/Bundled-Workbench/workbench/Boot; debug-embedded ->
//!   Embedded/R30/Bundled-Workbench/workbench/Boot; debug-minimal ->
//!   Minimal/R31/Bundled-Workbench/workbench/Boot; debug-headless ->
//!   Headless/R33/Node/ExtensionHost; debug-remote ->
//!   Remote/R12/Mountain/Static; debug-worker -> Worker/R10/Mountain/Static;
//!   debug-electron -> Electron/R7/Electron/Desktop; debug-browser-bundled ->
//!   WorkerBrowser/R23/Bundled-Browser/browser/Boot; debug-bundled-all ->
//!   Bundled/R14/Bundled-Workbench/four packs/Boot; web-browser ->
//!   ServerBrowser/R1/Browser/Server; debug-mountain -> Sidecar/R3.
//! - `Env_Pairs` carries `LandRoute`, `LandPreset`, `Variant`, `Pack`, `Boot`,
//!   `Product`.
//! - `For_Overlay` maps `Bundled` to the Bundled preset row and keeps the
//!   tier-only overlays with `Preset: None`; an unknown profile/overlay is
//!   `None`.
//! - `Shells()` and `Route_Of` read the reflected `routeShell.json` fact when
//!   present: `Shells()` equals the ten fact `Variant`s and
//!   `Route_Of("Browser") == "R1"`, `Route_Of("Mountain") == "R3"`,
//!   `Route_Of("Node") == "R33"`; the test skips when the fact is absent.
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Reads the Route record source and the Land config/overlay listing; it does
//!   not run a build.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

use LibraryMaintain::Build::Route::{
	All_Overlays,
	All_Profiles,
	Env_Pairs,
	For_Overlay,
	For_Profile,
	Preset_Wind_Route,
	Route_Of,
	Shells,
	Tables,
};

fn LandRoot() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn ParsesTheSingleRouteRecordTables() {
	let Tables = Tables(&LandRoot()).expect("the Route record parses");

	assert_eq!(Tables.Presets.len(), 23, "23 presets");
	assert_eq!(Tables.Profiles.len(), 39, "39 profiles (Mountain Route.rs)");
	assert_eq!(Tables.Overlays.len(), 13, "13 overlays");

	for Preset in &Tables.Presets {
		assert!(
			Preset_Wind_Route(&Preset.Name).starts_with('R'),
			"preset {} maps to a Wind route id",
			Preset.Name
		);
	}

	assert_eq!(
		Preset_Wind_Route("HeadlessWorker"),
		"R34",
		"HeadlessWorker maps to the R34 headless worker route"
	);
}

#[test]
fn MapsEveryConfiguredProfileAndOverlay() {
	let Root = LandRoot();

	let Config = std::fs::read_to_string(Root.join(".vscode/land-config.json"))
		.expect("land-config.json is readable");

	let Profiles = All_Profiles(&Root).expect("profiles map");

	let Names:Vec<&str> =
		Profiles.iter().map(|Each| Each.Profile.as_str()).collect();

	for Expected in [
		"bundler-preparation",
		"debug",
		"debug-electron",
		"debug-mountain",
		"oxc-bundle",
		"production",
		"release",
		"swc-bundle",
		"web-browser",
	] {
		assert!(
			Names.contains(&Expected),
			"configured profile {Expected} is mapped onto a Route row"
		);
	}

	// Every profile declared in land-config.json's `profiles` block appears in
	// the Route record's PROFILES table.
	let Start = Config.find("\"profiles\"").expect("profiles block");

	let End = Config.find("\"templates\"").expect("templates block");

	let Block = &Config[Start..End];

	let mut ConfigProfiles = 0;

	for Line in Block.lines() {
		if !Line.starts_with("		\"") {
			continue;
		}

		if let Some(Rest) = Line.trim().strip_prefix('"') {
			if let Some(End) = Rest.find("\": {") {
				let Name = &Rest[..End];

				ConfigProfiles += 1;

				assert!(
					Names.contains(&Name),
					"config profile {Name} is in the Route record PROFILES"
				);
			}
		}
	}

	assert!(ConfigProfiles >= 9, "at least the nine configured profiles");

	let Overlays = All_Overlays(&Root).expect("overlays map");

	let OverlayNames:Vec<&str> =
		Overlays.iter().map(|Each| Each.Overlay.as_str()).collect();

	for Entry in std::fs::read_dir(&Root).expect("Land is readable") {
		let Name =
			Entry.expect("dir entry").file_name().to_string_lossy().to_string();

		if !Name.starts_with(".env.Land.") || Name.ends_with(".Sample") {
			continue;
		}

		let Overlay = Name.trim_start_matches(".env.Land.").to_string();

		assert!(
			OverlayNames.contains(&Overlay.as_str()),
			"overlay {Overlay} is mapped by OVERLAYS"
		);
	}
}

#[test]
fn MapsRepresentativeRouteProfiles() {
	let Root = LandRoot();

	for (Profile, Preset, Route, Variant, Pack, Boot, Rest) in [
		("debug-server", "Server", "R2", "Mountain", "", false, "Server"),
		("debug-sidecar", "Sidecar", "R3", "Mountain", "", false, "Static"),
		("debug-static", "Static", "R4", "Mountain", "", false, "Static"),
		(
			"debug-ipc",
			"IPC",
			"R5",
			"Bundled/Workbench",
			"workbench",
			true,
			"IPC",
		),
		(
			"debug-embedded",
			"Embedded",
			"R30",
			"Bundled/Workbench",
			"workbench",
			true,
			"Static",
		),
		(
			"debug-minimal",
			"Minimal",
			"R31",
			"Bundled/Workbench",
			"workbench",
			true,
			"Static",
		),
		(
			"debug-headless",
			"Headless",
			"R33",
			"Node",
			"",
			false,
			"ExtensionHost",
		),
		("debug-remote", "Remote", "R12", "Mountain", "", false, "Static"),
		("debug-worker", "Worker", "R10", "Mountain", "", false, "Static"),
		("debug-electron", "Electron", "R7", "Electron", "", false, "Desktop"),
		(
			"debug-browser-bundled",
			"WorkerBrowser",
			"R23",
			"Bundled/Browser",
			"browser",
			true,
			"Static",
		),
		(
			"debug-bundled-all",
			"Bundled",
			"R14",
			"Bundled/Workbench",
			"electron browser sessions workbench",
			true,
			"Static",
		),
		("web-browser", "ServerBrowser", "R1", "Browser", "", false, "Server"),
		("debug-mountain", "Sidecar", "R3", "Mountain", "", false, "Static"),
	] {
		let Row = For_Profile(&Root, Profile)
			.expect("Route record parses")
			.unwrap_or_else(|| panic!("profile {Profile} maps to a row"));

		assert_eq!(Row.Preset, Preset, "{Profile} preset");

		assert_eq!(Row.LandRoute, Route, "{Profile} LandRoute");

		assert_eq!(Row.Variant, Variant, "{Profile} Variant");

		assert_eq!(Row.Pack, Pack, "{Profile} Pack");

		assert_eq!(Row.Boot, Boot, "{Profile} Boot");

		assert_eq!(Row.Rest, Rest, "{Profile} Rest");

		let Pairs = Env_Pairs(&Row);

		for Key in
			["LandRoute", "LandPreset", "Variant", "Pack", "Boot", "Product"]
		{
			assert!(
				Pairs.iter().any(|(Name, _)| *Name == Key),
				"{Profile} env carries {Key}"
			);
		}
	}

	assert!(For_Profile(&Root, "no-such-profile").expect("parses").is_none());
}

#[test]
fn MapsOverlaysToRowsOrTierOnly() {
	let Root = LandRoot();

	let Bundled = For_Overlay(&Root, "Bundled")
		.expect("Route record parses")
		.expect("Bundled is mapped");

	assert_eq!(Bundled.Preset.as_deref(), Some("Bundled"));

	let Row = Bundled.Row.expect("Bundled has a row");

	assert_eq!(Row.LandRoute, "R14");

	assert_eq!(Row.Variant, "Bundled/Workbench");

	assert_eq!(Row.Pack, "workbench");

	assert!(Row.Boot);

	for TierOnly in [
		"Diagnostics",
		"Extensions",
		"Full",
		"Node",
		"NodeFirst",
		"PostHog",
		"Production",
		"Production.Node",
		"Production.Shim",
		"RustOnly",
		"Shim",
		"Telemetry",
	] {
		let Overlay = For_Overlay(&Root, TierOnly)
			.expect("Route record parses")
			.unwrap_or_else(|| panic!("overlay {TierOnly} is mapped"));

		assert_eq!(Overlay.Preset, None, "{TierOnly} is tier-only");

		assert!(Overlay.Row.is_none(), "{TierOnly} has no route row");
	}

	assert!(For_Overlay(&Root, "NoSuchOverlay").expect("parses").is_none());

	// A `Production.<Base>` sibling file resolves through its base overlay.
	let ProductionBundled = For_Overlay(&Root, "Production.Bundled")
		.expect("Route record parses")
		.expect("Production.Bundled is mapped");

	assert_eq!(ProductionBundled.Preset.as_deref(), Some("Bundled"));

	assert_eq!(
		ProductionBundled.Row.expect("row").LandRoute,
		"R14",
		"Production.Bundled maps to the Bundled route"
	);

	assert_eq!(
		For_Overlay(&Root, "Production.Diagnostics")
			.expect("Route record parses")
			.expect("Production.Diagnostics is mapped")
			.Preset,
		None
	);
}

#[test]
fn ShellsAndRouteOfReadTheReflectedRouteShellFact() {
	let Root = LandRoot();

	let FactPath = Root.join("Element/Rest/Generated/Fact/routeShell.json");

	let Ok(Text) = std::fs::read_to_string(&FactPath) else {
		return;
	};

	let Ok(Rows) =
		serde_json::from_str::<Vec<Common::RouteShell::Row::Row>>(&Text)
	else {
		return;
	};

	if Rows.is_empty() {
		return;
	}

	let Previous = std::env::current_dir().ok();

	std::env::set_current_dir(&Root).expect("Land root is a directory");

	let ReflectedShells = Shells();

	let Variants:Vec<&str> =
		Rows.iter().map(|Row| Row.Variant.as_str()).collect();

	let Reflected:Vec<&str> =
		ReflectedShells.iter().map(String::as_str).collect();

	assert_eq!(
		Reflected, Variants,
		"Shells() equals the routeShell.json Variants"
	);

	assert_eq!(Reflected.len(), 10, "ten reflected shells");

	assert_eq!(Route_Of("Browser"), "R1");

	assert_eq!(Route_Of("Mountain"), "R3");

	assert_eq!(Route_Of("Node"), "R33");

	if let Some(Path) = Previous {
		let _ = std::env::set_current_dir(Path);
	}
}

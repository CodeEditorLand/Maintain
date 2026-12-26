//! # Test::Build::Route::Route::MapsRepresentativeRouteProfiles: MapsRepresentativeRouteProfiles

#[test]
fn Fn() {

	let Root = crate::Support::LandRoot::Fn();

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

use std::path::{Path, PathBuf};

use LibraryMaintain::Build::Resolution::Route::{
	Output::Env_Pairs::Fn as Env_Pairs,
	Overlay::{
		All_Overlays::Fn as All_Overlays,
		For_Overlay::Fn as For_Overlay,
	},
	Parse::Tables::Fn as Tables,
	Preset::{
		Preset_Wind_Route::Fn as Preset_Wind_Route,
		Route_Of::Fn as Route_Of,
		Shells::Fn as Shells,
	},
	Profile::{
		All_Profiles::Fn as All_Profiles,
		For_Profile::Fn as For_Profile,
	},
};

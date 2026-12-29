//! # Test::Build::Route::Route::MapsEveryConfiguredProfileAndOverlay: MapsEveryConfiguredProfileAndOverlay

#[test]
fn Fn() {
	let Root = crate::Support::LandRoot::Fn();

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

	assert_eq!(
		ConfigProfiles, 9,
		"every configured profile appears in the Route record PROFILES"
	);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Build::Resolution::Route::{
	Output::Environment_Pairs::Fn as Environment_Pairs,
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

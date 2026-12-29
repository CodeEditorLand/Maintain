//! # Test::Build::Route::Route::ParsesTheSingleRouteRecordTables: ParsesTheSingleRouteRecordTables

#[test]
fn Fn() {
	let Tables = Tables(&crate::Support::LandRoot::Fn())
		.expect("the Route record parses");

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

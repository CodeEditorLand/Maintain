//! # Test::Build::Route::Route::ParsesTheSingleRouteRecordTables: ParsesTheSingleRouteRecordTables

#[test]
fn ParsesTheSingleRouteRecordTables() {
	let Tables = Tables(&crate::Support::LandRoot::Fn())
		.expect("the Route record parses");

	assert_eq!(
		Tables.Presets.len(),
		Common::Domain::Route::Presets::Const::Const.len(),
		"presets equal the canonical Common Domain Route Presets table"
	);

	assert_eq!(
		Tables.Profiles.len(),
		Common::Domain::Route::Profiles::Const.len(),
		"profiles equal the canonical Common Domain Route Profiles table"
	);

	assert_eq!(
		Tables.Overlays.len(),
		Common::Domain::Route::Overlays::Const.len(),
		"overlays equal the canonical Common Domain Route Overlays table"
	);

	assert_eq!(Tables.Overlays.len(), 18, "18 overlays");

	assert_eq!(
		LibraryMaintain::Build::Resolution::Route::Preset::Presets::List()
			.len(),
		Common::Domain::Route::Routes::All_Presets::Fn().len(),
		"preset names equal the canonical Common Domain Route All_Presets"
	);

	assert_eq!(
		LibraryMaintain::Build::Resolution::Route::Preset::Presets::List()
			.len(),
		25,
		"25 Wind route presets including Legacy and Offline"
	);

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

use LibraryMaintain::Build::Resolution::Route::{
	Parse::Tables::Fn as Tables,
	Preset::Preset_Wind_Route::Fn as Preset_Wind_Route,
};

//! # Test::Build::Route::Route::ParsesTheSingleRouteRecordTables: ParsesTheSingleRouteRecordTables

#[test]
fn Fn() {
	let Tables = Tables(&crate::Support::LandRoot::Fn())
		.expect("the Route record parses");

	assert_eq!(Tables.Presets.len(), 23, "23 presets");

	assert_eq!(
		Tables.Profiles.len(),
		Common::Domain::Route::Profiles::Const.len(),
		"profiles equal the canonical Common Domain Route Profiles table"
	);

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

use LibraryMaintain::Build::Resolution::Route::{
	Parse::Tables::Fn as Tables,
	Preset::Preset_Wind_Route::Fn,
};

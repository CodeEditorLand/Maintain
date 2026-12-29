//! # Test::Build::Route::Route::MapsOverlaysToRowsOrTierOnly: MapsOverlaysToRowsOrTierOnly

#[test]
fn Fn() {
	let Root = crate::Support::LandRoot::Fn();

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

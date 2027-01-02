//! # Test::Build::Route::Route::MapsOverlaysToRowsOrTierOnly: MapsOverlaysToRowsOrTierOnly

#[test]
fn MapsOverlaysToRowsOrTierOnly() {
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
		"Production.Bundled",
		"Production.Diagnostics",
		"Production.Extensions",
		"Production.Node",
		"Production.Shim",
		"Production.Telemetry",
 		"Reactor",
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
}

use LibraryMaintain::Build::Resolution::Route::Overlay::For_Overlay::Fn as For_Overlay;

//! # Test::Build::Route::Route::MapsEveryConfiguredProfileAndOverlay: every configured profile maps onto the Route record

/// Every build profile declared by the typed `Configuration::Load::Workspace`
/// owner maps onto a Route record profile; the config reader and profile table
/// are the single owners of the loaded names and mappings.
#[test]
fn MapsEveryConfiguredProfileAndOverlay() {
	let Root = crate::Support::LandRoot::Fn();

	let Config = Load_Workspace(&Root.to_string_lossy())
		.expect("land-config.json loads through Configuration::Load::Workspace");

	assert!(!Config.Profiles.is_empty(), "land-config.json declares build profiles");

	let Profiles = All_Profiles(&Root).expect("profiles map");

	let Names: Vec<&str> =
		Profiles.iter().map(|Each| Each.Profile.as_str()).collect();

	for Name in Config.Profiles.keys() {
		assert!(
			Names.contains(&Name.as_str()),
			"config profile {Name} is in the Route record PROFILES"
		);
	}
}

use LibraryMaintain::{
	Build::Resolution::Route::Profile::All_Profiles::Fn as All_Profiles,
	Configuration::Load::Workspace::Fn as Load_Workspace,
};

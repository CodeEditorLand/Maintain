//! # Test::Build::Variant::Environment::RouteEnvMapsShellsToLandRouteAndCanonicalVariant: RouteEnvMapsShellsToLandRouteAndCanonicalVariant

#[test]
fn Fn() {
	assert_eq!(
		Route_Env("mountain").expect("mountain resolves"),
		vec![
			("LandRoute", "R3".to_string()),
			("Variant", "Mountain".to_string()),
		]
	);

	assert_eq!(
		Route_Env("Bundled/Workbench").expect("bundled resolves"),
		vec![
			("LandRoute", "R30".to_string()),
			("Variant", "Bundled/Workbench".to_string()),
		]
	);

	assert_eq!(
		Route_Env("browser").expect("browser resolves"),
		vec![
			("LandRoute", "R1".to_string()),
			("Variant", "Browser".to_string()),
		]
	);
}

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::Enum;
use LibraryMaintain::{
	Build::Resolution::Variant::{
		Route::{
			Canonical_Route::Fn as Canonical_Route,
			Route_Env::Fn as Route_Env,
			Route_Of::Fn as Route_Of,
			Shells::Fn as Shells,
		},
		Shell::Apply_Shell::Fn as Apply_Shell,
	},
};

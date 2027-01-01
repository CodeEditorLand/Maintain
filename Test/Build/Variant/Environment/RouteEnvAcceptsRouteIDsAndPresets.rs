//! # Test::Build::Variant::Environment::RouteEnvAcceptsRouteIDsAndPresets: RouteEnvAcceptsRouteIDsAndPresets

#[test]
fn RouteEnvAcceptsRouteIDsAndPresets() {

	assert_eq!(
		Route_Env("R30").expect("R30 resolves"),

		vec![("LandRoute", "R30".to_string())]
	);

	assert_eq!(
		Route_Env("r5").expect("r5 resolves"),

		vec![("LandRoute", "R5".to_string())]
	);

	assert_eq!(
		Route_Env("sidecar").expect("sidecar resolves"),

		vec![("LandRoute", "Sidecar".to_string())]
	);

	assert!(Route_Env("").expect("empty resolves").is_empty());

	assert!(Route_Env("   ").expect("blank resolves").is_empty());
}

use LibraryMaintain::Build::Resolution::Variant::Route::Route_Env::Fn;

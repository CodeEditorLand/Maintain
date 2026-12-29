//! # Test::Build::Variant::Route::ApplyShellCarriesLandRoute: ApplyShellCarriesLandRoute

#[test]
fn Fn() {
	let mut Mountain = BBTreeMap::new();

	Apply_Shell("Mountain", &mut Mountain);

	assert_eq!(Mountain.get("Variant").map(String::as_str), Some("Mountain"));

	assert_eq!(Mountain.get("LandRoute").map(String::as_str), Some("R3"));

	assert_eq!(Mountain.get("Pack").map(String::as_str), Some(""));

	assert_eq!(Mountain.get("Boot").map(String::as_str), Some("false"));

	assert_eq!(Mountain.get("Mountain").map(String::as_str), Some("true"));

	let mut Bundled = BBTreeMap::new();

	Apply_Shell("Bundled/Workbench", &mut Bundled);

	assert_eq!(Bundled.get("LandRoute").map(String::as_str), Some("R30"));

	assert_eq!(Bundled.get("Pack").map(String::as_str), Some("workbench"));

	assert_eq!(Bundled.get("Boot").map(String::as_str), Some("true"));

	assert_eq!(Bundled.get("Mountain").map(String::as_str), Some("true"));

	let mut Node = BBTreeMap::new();

	Apply_Shell("Node", &mut Node);

	assert_eq!(Node.get("LandRoute").map(String::as_str), Some("R33"));

	assert_eq!(Node.get("Browser").map(String::as_str), Some("true"));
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

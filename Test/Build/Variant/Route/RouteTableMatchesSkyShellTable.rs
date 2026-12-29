//! # Test::Build::Variant::Route::RouteTableMatchesSkyShellTable: RouteTableMatchesSkyShellTable

#[test]
fn Fn() {
	let Expected = [
		("Browser", "R1"),
		("BrowserProxy", "R8"),
		("Electron", "R7"),
		("Mountain", "R3"),
		("Node", "R33"),
		("Bundled/Browser", "R40"),
		("Bundled/Electron", "R7"),
		("Bundled/Sessions", "R40"),
		("Bundled/Workbench", "R30"),
		("Mountain/WebviewHost", "R35"),
	];

	assert_eq!(Shells().len(), Expected.len(), "ten shells are mapped");

	for (Shell, Route) in Expected {
		assert!(
			Shells().iter().any(|Each| Each == Shell),
			"shell {Shell} is declared in Shells"
		);

		assert_eq!(Route_Of(Shell), Route, "shell {Shell} maps to {Route}");
	}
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

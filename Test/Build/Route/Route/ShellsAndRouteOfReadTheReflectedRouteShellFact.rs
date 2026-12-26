//! # Test::Build::Route::Route::ShellsAndRouteOfReadTheReflectedRouteShellFact: ShellsAndRouteOfReadTheReflectedRouteShellFact

#[test]
fn Fn() {

	let Root = crate::Support::LandRoot::Fn();

	let FactPath = Root.join("Element/Rest/Generated/Fact/routeShell.json");

	let Ok(Text) = std::fs::read_to_string(&FactPath) else {
		return;
	};

	let Ok(Rows) =
		serde_json::from_str::<Vec<Common::RouteShell::Row::Row>>(&Text)

	else {
		return;
	};

	if Rows.is_empty() {
		return;
	}

	let Previous = std::env::current_dir().ok();

	std::env::set_current_dir(&Root).expect("Land root is a directory");

	let ReflectedShells = Shells();

	let Variants:Vec<&str> =
		Rows.iter().map(|Row| Row.Variant.as_str()).collect();

	let Reflected:Vec<&str> =
		ReflectedShells.iter().map(String::as_str).collect();

	assert_eq!(
		Reflected, Variants,

		"Shells() equals the routeShell.json Variants"
	);

	assert_eq!(Reflected.len(), 10, "ten reflected shells");

	assert_eq!(Route_Of("Browser"), "R1");

	assert_eq!(Route_Of("Mountain"), "R3");

	assert_eq!(Route_Of("Node"), "R33");

	if let Some(Path) = Previous {
		let _ = std::env::set_current_dir(Path);
	}
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Build::Resolution::Route::{
	Output::Env_Pairs::Fn as Env_Pairs,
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

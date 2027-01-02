//! # Test::Build::Route::Route::ShellsAndRouteOfReadTheReflectedRouteShellFact: ShellsAndRouteOfReadTheReflectedRouteShellFact

#[test]
fn ShellsAndRouteOfReadTheReflectedRouteShellFact() {
	let Root = crate::Support::LandRoot::Fn();

	let FactPath = Root.join("Target/Knowledge.redb");

	let Ok(Rows) = Store::Upstream::RouteShell::Read(&FactPath) else {
		return;
	};

	if Rows.is_empty() {
		return;
	}

	let Previous = std::env::current_dir().ok();

	std::env::set_current_dir(&Root).expect("Land root is a directory");

	let ReflectedShells = Shells();

	let Variants: Vec<&str> =
		Rows.iter().map(|Row| Row.Variant.as_str()).collect();

	let Reflected: Vec<&str> =
		ReflectedShells.iter().map(String::as_str).collect();

	assert_eq!(
		Reflected, Variants,
		"Shells() equals the typed RouteShell Variants"
	);

	assert_eq!(
		Reflected.len(),
		Common::Domain::RouteShell::Table::Const.len(),
		"Shells() equals the canonical RouteShell Table rows"
	);

	assert_eq!(Route_Of("Browser"), "R1");

	assert_eq!(Route_Of("Mountain"), "R3");

	assert_eq!(Route_Of("Node"), "R33");

	if let Some(Path) = Previous {
		let _ = std::env::set_current_dir(Path);
	}
}

use std::path::Path;

use LibraryMaintain::Build::Resolution::Route::Preset::{
	Route_Of::Fn as Route_Of,
	Shells::Fn as Shells,
};

//! # Build::Resolution::Variant::Shell::Apply_Shell: apply the shell's workbench flags, pack selection, `Variant` and `LandRoute`

/// Apply the shell's workbench flags, pack selection, `Variant` and
/// `LandRoute`. The boot flag and pack name come from the one canonical shell
/// table (`Common::Domain::RouteShell::Table`); the workbench flag is the
/// shell's workbench dimension.
pub fn Fn(Shell: &str, Environment: &mut BBTreeMap<String, String>) {
	for Key in [
		"Browser",
		"BrowserProxy",
		"Electron",
		"Mountain",
		"Wind",
		"Pack",
		"Boot",
		Common::Domain::Route::Environment::Route,
	] {
		Environment.remove(Key);
	}

	let Row = Common::Domain::RouteShell::Table::Find(Shell);

	let Boot = Row.map(|Each| Each.Boot).unwrap_or(false);

	let Pack = Row.map(|Each| Each.PackName).unwrap_or("");

	let Workbench = Common::Domain::RouteShell::Table::Workbench_Flag_Of(Shell);

	match Workbench {
		"Browser" => {
			Environment.insert("Browser".to_string(), "true".to_string());
		},

		"BrowserProxy" => {
			Environment.insert("Browser".to_string(), "true".to_string());

			Environment.insert("BrowserProxy".to_string(), "true".to_string());
		},

		"Electron" => {
			Environment.insert("Electron".to_string(), "true".to_string());
		},

		"Mountain" => {
			Environment.insert("Mountain".to_string(), "true".to_string());
		},

		_ => {},
	}

	Environment.insert("Variant".to_string(), Shell.to_string());

	Environment.insert(
		Common::Domain::Route::Environment::Route.to_string(),
		Route_Of(Shell).to_string(),
	);

	Environment.insert("Pack".to_string(), Pack.to_string());

	Environment.insert(
		"Boot".to_string(),
		match Boot {
			true => "true".to_string(),

			false => "false".to_string(),
		},
	);
}

use bbtree::unsync::BBTreeMap;

use crate::Build::Resolution::Variant::Route::Route_Of::Fn as Route_Of;

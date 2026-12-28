//! # Watch::Environment: the environment the live provider publishes

/// The environment pairs the live provider needs, in application order:
/// `LiveReloadPort`, `TauriDev=true`, `Variant`, and `PATH` with
/// `<Root>/node_modules/.bin` first so the watcher's turbo `prepublishOnly`
/// children resolve the workspace tools.
///
/// `TauriDev=true` keeps Rest's owner classifier from rebuilding Mountain
/// itself: Tauri dev owns the Mountain rebuild and app restart.
pub fn Fn(Root:&Path, Port:u16, Variant:&str) -> Vec<(String, String)> {

	let Bin = Root.join("node_modules").join(".bin");

	let Path = crate::Runtime::Shell::Environment::Path::Fn(&[Bin]);

	vec![
		(String::from("LiveReloadPort"), Port.to_string()),

		(String::from("TauriDev"), String::from("true")),

		(String::from("Variant"), Variant.to_string()),

		(String::from("PATH"), Path),
	]
}

use std::path::Path;

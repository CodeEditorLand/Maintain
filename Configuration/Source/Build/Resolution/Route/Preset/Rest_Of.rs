//! # Build::Resolution::Route::Preset::Rest_Of: The Rest `Product` flavour for a preset's compile set.

/// The Rest `Product` flavour for a preset's compile set.
pub(crate) fn Fn(Preset:&Preset) -> String {
	if Preset.Compile.contains("Server") {
		return "Server".to_string();
	}

	if Preset.Compile.contains("Desktop") {
		return "Desktop".to_string();
	}

	if Preset.Compile.contains("IPC") {
		return "IPC".to_string();
	}

	let Static = Preset.Compile.contains("Static");

	let Worker = Preset.Compile.contains("ExtensionHostWorker");

	// A headless worker route (Workbench=None) has no workbench module to
	// compile: only the upstream browser worker extension-host entry.
	if Worker && Preset.Workbench == "None" {
		return "ExtensionHostWorker".to_string();
	}

	// The `Static,ExtensionHostWorker` compile set compiles the static web
	// workbench plus the upstream worker entry in one Rest product.
	if Static && Worker {
		return "WorkerBrowser".to_string();
	}

	if Static {
		return "Static".to_string();
	}

	if Worker {
		return "ExtensionHostWorker".to_string();
	}

	if Preset.Compile.contains("ExtensionHost") {
		return "ExtensionHost".to_string();
	}

	"Static".to_string()
}

use crate::Build::Resolution::Route::{
	Table::{
		Preset::TablePreset as Preset,
	},
};
use self::Fn as Rest_Of;

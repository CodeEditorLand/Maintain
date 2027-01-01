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

	if Preset.Compile.contains("Static") {
		return "Static".to_string();
	}

	if Preset.Compile.contains("ExtensionHostWorker") {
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

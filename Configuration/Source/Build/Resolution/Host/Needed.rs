//! # Build::Resolution::Host::Needed: Whether a host entry's artefact is needed by the preset's dimensions.

/// Whether a host entry's artefact is needed by the preset's dimensions.
pub(crate) fn Fn(
	From:&str,

	To:&str,

	Preset:&crate::Build::Resolution::Route::Table::Preset::TablePreset,
) -> bool {

	if To.starts_with("Cocoon/") || From.contains("/Cocoon/") {
		return Preset.ExtensionHost == "CocoonNode"
			|| Preset.ExtensionHost == "CocoonInProcess";
	}

	if To.ends_with("Vine.proto") {
		return Preset.ExtensionHost == "CocoonNode";
	}

	if To.ends_with("node_modules.asar") {
		return Preset.Shell == "Electron";
	}

	if To == "Worker.js" || To == "Worker" || To == "Telemetry" {
		return Preset.Shell == "Tauri"
			&& Preset.Workbench != "Server"
			&& Preset.Workbench != "None";
	}

	if To.starts_with("Static/Application/")

		|| To == "Static/extensions"
		|| To.starts_with("Static/extensions/")

	{
		return Preset.Workbench != "Server" && Preset.Workbench != "None";
	}

	true
}

use crate::Build::Resolution::Host::{
	Resolution::HostResolution as Resolution,
};

use self::Fn as Needed;

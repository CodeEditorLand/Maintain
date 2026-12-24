//! # Build::Resolution::Host::Needed: Whether a host entry's artefact is needed by the preset's dimensions.

use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Needed;
use crate::Build::Resolution::Host::Resolution::Struct as Resolution;
use crate::Build::Resolution::Host::Resource_Key::Fn as Resource_Key;
use crate::Build::Resolution::Host::Workbench_Route::Fn as Workbench_Route;
use crate::Build::Resolution::Host::Resolve::Fn as Resolve;
use crate::Build::Resolution::Host::Server_Entry::Fn as Server_Entry;

/// Whether a host entry's artefact is needed by the preset's dimensions.
pub(crate) fn Fn(
	Entry:&Store::Interface::Host::Declaration::Entry::Type,

	Preset:&crate::Build::Resolution::Route::Table::Preset::Struct,
) -> bool {
	let To = Entry.To.as_str();

	if To.starts_with("Cocoon/") || Entry.From.as_str().contains("/Cocoon/") {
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

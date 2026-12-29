//! # Build::Resolution::Route::Preset::Route_Of: The representative Wind route id of a shell variant, read from the

/// The representative Wind route id of a shell variant, read from the
/// reflected `Upstream::RouteShell` store rows (`Row.RouteID` looked up by
/// `Variant`); authored fallback when the store table is absent/unreadable.
pub fn Fn(Shell:&str) -> &'static str {
	if let Some((_, Route)) =
		Shell_Routes().iter().find(|(Variant, _)| Variant == Shell)
	{
		return *Route;
	}

	match Shell {
		"Browser" => "R1",

		"BrowserProxy" => "R8",

		"Electron" => "R7",

		"Mountain" => "R3",

		"Node" => "R33",

		"Bundled/Browser" => "R40",

		"Bundled/Electron" => "R7",

		"Bundled/Sessions" => "R40",

		"Bundled/Workbench" => "R30",

		"Mountain/WebviewHost" => "R35",

		_ => "R3",
	}
}

use std::{path::Path, sync::OnceLock};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Route::{
		Output::{Environment_Pairs::Fn as Environment_Pairs, Summary::Fn as Summary},
		Overlay::{
			All_Overlays::Fn as All_Overlays,
			For_Overlay::Fn as For_Overlay,
			Resolve_Overlay::Fn as Resolve_Overlay,
		},
		Parse::{
			Block::Fn as Block,
			EXTRA_PROFILES::Const as EXTRA_PROFILES,
			Entries::Fn as Entries,
			RECORD::Const as RECORD,
			Strings::Fn as Strings,
			Strip_Comments::Fn as Strip_Comments,
			Tables::Fn as Tables,
		},
		Preset::{
			Preset_Row::Fn as Preset_Row,
			Preset_Wind_Route::Fn as Preset_Wind_Route,
			Presets::Const as Presets,
			Rest_Of::Fn as Rest_Of,
			Shell_Routes::Fn as Shell_Routes,
			Shells::Fn as Shells,
		},
		Profile::{
			All_Profiles::Fn as All_Profiles,
			For_Profile::Fn as For_Profile,
			Is_Bundled_Profile::Fn as Is_Bundled_Profile,
			Row_Of::Fn as Row_Of,
		},
		Shell::{
			AUTHORED_ROUTES::Const as AUTHORED_ROUTES,
			AUTHORED_SHELLS::Const as AUTHORED_SHELLS,
			ROUTE_SHELL_FACT_PATHS::Const as ROUTE_SHELL_FACT_PATHS,
			Route_Shell_Fact::Fn as Route_Shell_Fact,
			Route_Shell_Fact_Cache::Static as ROUTE_SHELL_FACT,
			SHELL_ROUTES::Static as SHELL_ROUTES,
			SHELLS::Static as SHELLS,
		},
		Table::{
			Overlay::Struct as Overlay,
			Overlay_Row::Struct as Overlay_Row,
			Preset::Struct as Preset,
			Profile::Struct as Profile,
			Route_Row::Struct as Route_Row,
			Tables::Struct as Tables,
		},
	},
};
use self::Fn as Route_Of;

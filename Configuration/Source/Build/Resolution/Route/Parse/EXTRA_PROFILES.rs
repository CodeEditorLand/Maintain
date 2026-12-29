//! # Build::Resolution::Route::Parse::EXTRA_PROFILES: Configured profiles (`Land/.vscode/land-config.json`) that Mountain's

/// Configured profiles (`Land/.vscode/land-config.json`) that Mountain's
/// `PROFILES` table does not list: mapped here so none is discarded, to be
/// lifted into `Route.rs` by Mountain.
pub const Const:[(&str, &str); 9] = [
	("release-server", "Server"),
	("release-sidecar", "Sidecar"),
	("release-minimal", "Minimal"),
	// Presets Mountain's `PROFILES` does not name a profile for yet: each
	// preset stays reachable through `--Profile <name>`.
	("debug-server-node", "ServerNode"),
	("production-server-node", "ServerNode"),
	("debug-grove", "Grove"),
	("production-grove", "Grove"),
	("debug-grove-web", "GroveWeb"),
	("production-grove-web", "GroveWeb"),
];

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
			Route_Of::Fn as Route_Of,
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
use self::Const as EXTRA_PROFILES;

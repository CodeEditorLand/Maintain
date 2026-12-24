//! # Build::Resolution::Route::Preset::Preset_Wind_Route: The representative Wind route id for a Mountain preset.

/// The representative Wind route id for a Mountain preset.
pub fn Fn(Preset:&str) -> &'static str {
	match Preset {
		"Bundled" => "R14",

		"Electron" => "R7",

		"Embedded" => "R30",

		"Grove" => "R6",

		"GroveWeb" => "R18",

		"Headless" => "R33",

		"HeadlessWorker" => "R34",

		"IPC" => "R5",

		"Minimal" => "R31",

		"Remote" => "R12",

		"Server" => "R2",

		"ServerBrowser" => "R1",

		"ServerNode" => "R33",

		"Sidecar" => "R3",

		"Sky" => "R25",

		"Static" => "R4",

		"Worker" => "R10",

		"WorkerBrowser" => "R23",

		"VineGRPC" => "R3",

		"VineGRPCWeb" => "R3",

		"SkyVineGRPCWeb" => "R25",

		"BundledVineGRPCWeb" => "R14",

		"WorkerVineGRPCWeb" => "R10",

		_ => "R3",
	}
}

use std::{path::Path, sync::OnceLock};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Preset_Wind_Route;
use crate::Build::Resolution::Route::Table::Preset::Struct as Preset;
use crate::Build::Resolution::Route::Table::Profile::Struct as Profile;
use crate::Build::Resolution::Route::Table::Overlay::Struct as Overlay;
use crate::Build::Resolution::Route::Table::Tables::Struct as Tables;
use crate::Build::Resolution::Route::Table::Route_Row::Struct as Route_Row;
use crate::Build::Resolution::Route::Table::Overlay_Row::Struct as Overlay_Row;
use crate::Build::Resolution::Route::Parse::RECORD::Const as RECORD;
use crate::Build::Resolution::Route::Parse::EXTRA_PROFILES::Const as EXTRA_PROFILES;
use crate::Build::Resolution::Route::Parse::Block::Fn as Block;
use crate::Build::Resolution::Route::Parse::Strip_Comments::Fn as Strip_Comments;
use crate::Build::Resolution::Route::Parse::Entries::Fn as Entries;
use crate::Build::Resolution::Route::Parse::Strings::Fn as Strings;
use crate::Build::Resolution::Route::Shell::ROUTE_SHELL_FACT_PATHS::Const as ROUTE_SHELL_FACT_PATHS;
use crate::Build::Resolution::Route::Shell::Route_Shell_Fact_Cache::Static as ROUTE_SHELL_FACT;
use crate::Build::Resolution::Route::Shell::SHELLS::Static as SHELLS;
use crate::Build::Resolution::Route::Shell::SHELL_ROUTES::Static as SHELL_ROUTES;
use crate::Build::Resolution::Route::Shell::AUTHORED_SHELLS::Const as AUTHORED_SHELLS;
use crate::Build::Resolution::Route::Shell::AUTHORED_ROUTES::Const as AUTHORED_ROUTES;
use crate::Build::Resolution::Route::Shell::Route_Shell_Fact::Fn as Route_Shell_Fact;
use crate::Build::Resolution::Route::Preset::Shells::Fn as Shells;
use crate::Build::Resolution::Route::Preset::Shell_Routes::Fn as Shell_Routes;
use crate::Build::Resolution::Route::Preset::Route_Of::Fn as Route_Of;
use crate::Build::Resolution::Route::Preset::Presets::Const as Presets;
use crate::Build::Resolution::Route::Preset::Rest_Of::Fn as Rest_Of;
use crate::Build::Resolution::Route::Preset::Preset_Row::Fn as Preset_Row;
use crate::Build::Resolution::Route::Profile::Is_Bundled_Profile::Fn as Is_Bundled_Profile;
use crate::Build::Resolution::Route::Profile::Row_Of::Fn as Row_Of;
use crate::Build::Resolution::Route::Profile::For_Profile::Fn as For_Profile;
use crate::Build::Resolution::Route::Profile::All_Profiles::Fn as All_Profiles;
use crate::Build::Resolution::Route::Overlay::Resolve_Overlay::Fn as Resolve_Overlay;
use crate::Build::Resolution::Route::Overlay::For_Overlay::Fn as For_Overlay;
use crate::Build::Resolution::Route::Overlay::All_Overlays::Fn as All_Overlays;
use crate::Build::Resolution::Route::Output::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Resolution::Route::Output::Summary::Fn as Summary;
use crate::Build::Resolution::Route::Parse::Tables::Fn as Tables;

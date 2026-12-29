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

		"VinegRPC" => "R3",

		"VinegRPCWeb" => "R3",

		"SkyVinegRPCWeb" => "R25",

		"BundledVinegRPCWeb" => "R14",

		"WorkerVinegRPCWeb" => "R10",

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
use self::Fn as Preset_Wind_Route;

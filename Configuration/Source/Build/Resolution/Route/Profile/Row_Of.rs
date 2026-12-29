//! # Build::Resolution::Route::Profile::Row_Of: Map a profile and its preset onto a Route/Variant row.

/// Map a profile and its preset onto a Route/Variant row.
pub fn Fn(Profile:&str, Preset:&Preset) -> Route_Row {
	let BundledProfile = Is_Bundled_Profile(Profile);

	let (Variant, Pack, Boot) = match Preset.Shell.as_str() {
		"Tauri" => {
			if Preset.Workbench == "Bundled" || Preset.Workbench == "Embedded" {
				("Bundled/Workbench", "workbench", true)
			} else {
				("Mountain", "", false)
			}
		},

		"Browser" => {
			if Preset.Workbench == "Bundled" {
				("Bundled/Browser", "browser", true)
			} else if Preset.Workbench == "Sky" {
				("BrowserProxy", "", false)
			} else {
				("Browser", "", false)
			}
		},

		"Node" => ("Node", "", false),

		"Electron" => ("Electron", "", false),

		_ => ("Mountain", "", false),
	};

	let (Pack, Boot) = if BundledProfile {
		if Profile == "debug-bundled-all" {
			("electron browser sessions workbench".to_string(), true)
		} else if Pack.is_empty() {
			let Derived = match Variant {
				"Electron" => "electron",

				"Browser" => "browser",

				_ => "workbench",
			};

			(Derived.to_string(), true)
		} else {
			(Pack.to_string(), true)
		}
	} else {
		(Pack.to_string(), Boot)
	};

	Route_Row {
		Profile:Profile.to_string(),

		Preset:Preset.Name.clone(),

		LandRoute:Preset_Wind_Route(&Preset.Name).to_string(),

		Variant:Variant.to_string(),

		Pack,

		Boot,

		Rest:Rest_Of(Preset),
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
			Route_Of::Fn as Route_Of,
			Shell_Routes::Fn as Shell_Routes,
			Shells::Fn as Shells,
		},
		Profile::{
			All_Profiles::Fn as All_Profiles,
			For_Profile::Fn as For_Profile,
			Is_Bundled_Profile::Fn as Is_Bundled_Profile,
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
use self::Fn as Row_Of;

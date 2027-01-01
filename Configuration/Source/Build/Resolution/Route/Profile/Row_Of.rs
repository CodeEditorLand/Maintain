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

use crate::Build::Resolution::Route::{
	Preset::{
		Preset_Wind_Route::Fn as Preset_Wind_Route,
		Rest_Of::Fn as Rest_Of,
	},
	Profile::{
		Is_Bundled_Profile::Fn as Is_Bundled_Profile,
	},
	Table::{
		Preset::TablePreset as Preset,
		Profile::TableProfile as Profile,
		Route_Row::TableRoute_Row as Route_Row,
	},
};

use self::Fn as Row_Of;

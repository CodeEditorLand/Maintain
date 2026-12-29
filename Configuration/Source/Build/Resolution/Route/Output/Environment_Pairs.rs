//! # Build::Resolution::Route::Output::Environment_Pairs: The environment pairs a Route/Variant row contributes to the build.

/// The environment pairs a Route/Variant row contributes to the build.
///
/// `LandPreset` names the preset in Mountain's own vocabulary (`Server`,
/// `Sidecar`, ...) while `LandRoute` carries the Wind route id (`R2`, `R3`);
/// Mountain's build bakes the preset into its default route so the packaged
/// app opens the route it was built for.
pub fn Fn(Row:&Route_Row) -> Vec<(&'static str, String)> {
	vec![
		("LandRoute", Row.LandRoute.clone()),
		("LandPreset", Row.Preset.clone()),
		("Variant", Row.Variant.clone()),
		("Pack", Row.Pack.clone()),
		(
			"Boot",
			match Row.Boot {
				true => "true".to_string(),

				false => "false".to_string(),
			},
		),
		("Product", Row.Rest.clone()),
	]
}

use std::{path::Path, sync::OnceLock};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Route::{
		Output::Summary::Fn as Summary,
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
use self::Fn as Environment_Pairs;

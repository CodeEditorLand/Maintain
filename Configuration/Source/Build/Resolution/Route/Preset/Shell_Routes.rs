//! # Build::Resolution::Route::Preset::Shell_Routes: The shell -> representative Wind route id pairs from the reflected fact

/// The shell -> representative Wind route id pairs from the reflected fact
/// (authored fallback when absent/unreadable).
pub(crate) fn Fn() -> &'static [(String, &'static str)] {
	SHELL_ROUTES.get_or_init(|| {
		let Fact = Route_Shell_Fact();

		if Fact.is_empty() {
			return AUTHORED_ROUTES
				.iter()
				.map(|(Shell, Route)| ((*Shell).to_string(), *Route))
				.collect();
		}

		Fact.iter()
			.map(|Row| {
				(
					Row.Variant.clone(),
					Box::leak(Row.RouteID.clone().into_boxed_str())
						as &'static str,
				)
			})
			.collect()
	})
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
use self::Fn as Shell_Routes;

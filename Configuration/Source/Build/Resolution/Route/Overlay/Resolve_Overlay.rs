//! # Build::Resolution::Route::Overlay::Resolve_Overlay: Resolve one overlay entry from the record, or its `Production.<Base>`

/// Resolve one overlay entry from the record, or its `Production.<Base>`
/// sibling.
pub(crate) fn Fn(
	Tables:&Tables,

	Overlay:&str,
) -> Option<(Option<String>, Option<Route_Row>)> {
	let Lookup =
		|Name:&str| Tables.Overlays.iter().find(|Each| Each.Name == Name);

	let Entry = match Lookup(Overlay) {
		Some(Each) => Each,

		None => {
			match Overlay.strip_prefix("Production.") {
				Some(Base) => Lookup(Base)?,

				None => return None,
			}
		},
	};

	match &Entry.Preset {
		Some(Name) => {
			let Preset =
				Tables.Presets.iter().find(|Each| Each.Name == *Name)?;

			Some((
				Some(Name.clone()),
				Some(Row_Of(&format!("overlay-{Overlay}"), Preset)),
			))
		},

		None => Some((None, None)),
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
use self::Fn as Resolve_Overlay;

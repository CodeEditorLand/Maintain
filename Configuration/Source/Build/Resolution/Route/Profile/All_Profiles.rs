//! # Build::Resolution::Route::Profile::All_Profiles: Map every profile onto its Route/Variant row (none discarded).

/// Map every profile onto its Route/Variant row (none discarded).
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Route_Row>> {
	let Tables = Tables(LandRoot)?;

	let mut Out:Vec<Route_Row> = Vec::new();

	for Entry in &Tables.Profiles {
		let Preset = Tables
			.Presets
			.iter()
			.find(|Each| Each.Name == Entry.Preset)
			.ok_or_else(|| {
				Enum::Refused(format!(
					"{RECORD}: profile {} names unknown preset {}",
					Entry.Name, Entry.Preset
				))
			})?;

		Out.push(Row_Of(&Entry.Name, Preset));
	}

	for (Name, PresetName) in EXTRA_PROFILES {
		if Out.iter().any(|Each| Each.Profile == *Name) {
			continue;
		}

		let Preset = Tables
			.Presets
			.iter()
			.find(|Each| Each.Name == *PresetName)
			.ok_or_else(|| {
				Enum::Refused(format!(
					"{RECORD}: extra profile {Name} names unknown preset {PresetName}"
				))
			})?;

		Out.push(Row_Of(Name, Preset));
	}

	Ok(Out)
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
use self::Fn as All_Profiles;

//! # Build::Resolution::Route::Profile::For_Profile: Map one profile name onto its Route/Variant row; `None` for an unknown

/// Map one profile name onto its Route/Variant row; `None` for an unknown
/// profile.
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn Fn(LandRoot:&Path, Profile:&str) -> Type<Option<Route_Row>> {
	let Tables = Tables(LandRoot)?;

	let Entry = match Tables.Profiles.iter().find(|Each| Each.Name == Profile) {
		Some(Each) => Each.Name.clone(),

		None => {
			let Extra =
				match EXTRA_PROFILES.iter().find(|Each| Each.0 == Profile) {
					Some(Each) => Each.1,

					None => return Ok(None),
				};

			let Preset = Tables
				.Presets
				.iter()
				.find(|Each| Each.Name == Extra)
				.ok_or_else(|| {
					Enum::Refused(format!(
						"{RECORD}: extra profile {Profile} names unknown preset {Extra}"
					))
				})?;

			return Ok(Some(Row_Of(Profile, Preset)));
		},
	};

	let PresetName = Tables
		.Profiles
		.iter()
		.find(|Each| Each.Name == Entry)
		.map(|Each| Each.Preset.clone())
		.unwrap_or_default();

	let Preset =
		Tables.Presets.iter().find(|Each| Each.Name == PresetName).ok_or_else(
			|| {
				Enum::Refused(format!(
					"{RECORD}: profile {Profile} names unknown preset {PresetName}"
				))
			},
		)?;

	Ok(Some(Row_Of(Profile, Preset)))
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
use self::Fn as For_Profile;

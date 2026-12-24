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
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as For_Profile;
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
use crate::Build::Resolution::Route::Preset::Preset_Wind_Route::Fn as Preset_Wind_Route;
use crate::Build::Resolution::Route::Preset::Rest_Of::Fn as Rest_Of;
use crate::Build::Resolution::Route::Preset::Preset_Row::Fn as Preset_Row;
use crate::Build::Resolution::Route::Profile::Is_Bundled_Profile::Fn as Is_Bundled_Profile;
use crate::Build::Resolution::Route::Profile::Row_Of::Fn as Row_Of;
use crate::Build::Resolution::Route::Profile::All_Profiles::Fn as All_Profiles;
use crate::Build::Resolution::Route::Overlay::Resolve_Overlay::Fn as Resolve_Overlay;
use crate::Build::Resolution::Route::Overlay::For_Overlay::Fn as For_Overlay;
use crate::Build::Resolution::Route::Overlay::All_Overlays::Fn as All_Overlays;
use crate::Build::Resolution::Route::Output::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Resolution::Route::Output::Summary::Fn as Summary;
use crate::Build::Resolution::Route::Parse::Tables::Fn as Tables;

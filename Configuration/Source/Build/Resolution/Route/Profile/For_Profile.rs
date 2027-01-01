//! # Build::Resolution::Route::Profile::For_Profile: Map one profile name onto its Route/Variant row; `None` for an unknown

/// Map one profile name onto its Route/Variant row; `None` for an unknown
/// profile.
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be projected or a
/// profile names an unknown preset.
pub fn Fn(LandRoot:&Path, Profile:&str) -> ErrorResultType<Option<Route_Row>> {

	let Tables = Tables(LandRoot)?;

	let Some(Entry) = Tables.Profiles.iter().find(|Each| Each.Name == Profile)

	else {
		return Ok(None);
	};

	let Preset =
		Tables.Presets.iter().find(|Each| Each.Name == Entry.Preset).ok_or_else(
			|| {
				RuntimeErrorEnum::Refused(format!(
					"{RECORD}: profile {Profile} names unknown preset {}",

					Entry.Preset
				))
			},
		)?;

	Ok(Some(Row_Of(Profile, Preset)))
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use super::super::{
	Parse::{
		RECORD::Const as RECORD,
		Tables::Fn as Tables,
	},
	Table::{
		Profile::TableProfile as Profile,
		Route_Row::TableRoute_Row as Route_Row,
		Tables::TableTables as Tables,
	},
};

use super::Row_Of::Fn as Row_Of;

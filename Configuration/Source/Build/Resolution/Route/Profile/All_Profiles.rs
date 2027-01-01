//! # Build::Resolution::Route::Profile::All_Profiles: Map every profile onto its Route/Variant row (none discarded).

/// Map every profile onto its Route/Variant row (none discarded).
///
/// # Errors
///
/// Returns `Enum::Refused` when a profile names an unknown preset.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<Vec<Route_Row>> {

	let Tables = Tables(LandRoot)?;

	let mut Out:Vec<Route_Row> = Vec::new();

	for Entry in &Tables.Profiles {
		let Preset = Tables
			.Presets
			.iter()
			.find(|Each| Each.Name == Entry.Preset)
			.ok_or_else(|| {
				RuntimeErrorEnum::Refused(format!(
					"{RECORD}: profile {} names unknown preset {}",

					Entry.Name, Entry.Preset
				))
			})?;

		Out.push(Row_Of(&Entry.Name, Preset));
	}

	Ok(Out)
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

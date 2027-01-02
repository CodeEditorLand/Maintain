//! # Build::Resolution::Route::Preset::Preset_Row: the preset dimensions for a preset name (`Shell`, `Workbench`, `ExtensionHost`, `Transport`, `Compile`) from the single Route record

/// The preset dimensions for a preset name (`Shell`, `Workbench`,
/// `ExtensionHost`, `Transport`, `Compile`) from the single Route record.
pub fn Fn(LandRoot: &Path, Preset: &str) -> ErrorResultType<Option<Preset>> {
	let Tables = Tables(LandRoot)?;

	Ok(Tables.Presets.into_iter().find(|Each| Each.Name == Preset))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Build::Resolution::Route::{
	Parse::Tables::Fn as Tables,
	Table::{Preset::TablePreset as Preset, Tables::TableTables as Tables},
};
use self::Fn as Preset_Row;

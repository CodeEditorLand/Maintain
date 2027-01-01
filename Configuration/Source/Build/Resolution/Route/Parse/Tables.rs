//! # Build::Resolution::Route::Parse::Tables: Project the Route record tables from the one Common owner

/// Project the Route record tables from the one authored owner
/// (`Common::Domain::Route::{Presets,Profiles,Overlays}::Const`).
///
/// The tables are typed compile-time constants; nothing is parsed from Rust
/// source text at runtime. `Tables` stays the build-side projection shape the
/// route mappers consume.
///
/// # Errors
///
/// Returns `Enum::Refused` only when a table row carries an empty name.
pub fn Fn(_LandRoot: &Path) -> ErrorResultType<Tables> {
	let Presets = Common::Domain::Route::Presets::Const
		.iter()
		.map(|Each| {
			Preset {
				Name: Each.0.to_string(),

				Shell: Each.1.to_string(),

				Workbench: Each.2.to_string(),

				ExtensionHost: Each.3.to_string(),

				Transport: Each.4.to_string(),

				Compile: Each.5.to_string(),
			}
		})
		.collect::<Vec<_>>();

	let Profiles = Common::Domain::Route::Profiles::Const
		.iter()
		.map(|Each| {
			Profile { Name: Each.0.to_string(), Preset: Each.1.to_string() }
		})
		.collect::<Vec<_>>();

	let Overlays = Common::Domain::Route::Overlays::Const
		.iter()
		.map(|Each| {
			Overlay {
				Name: Each.Name.to_string(),

				Preset: Each.Preset.map(str::to_string),
			}
		})
		.collect::<Vec<_>>();

	if Presets.iter().any(|Each| Each.Name.is_empty())
		|| Profiles.iter().any(|Each| Each.Name.is_empty())
		|| Overlays.iter().any(|Each| Each.Name.is_empty())
	{
		return Err(RuntimeErrorEnum::Refused(format!(
			"{}: Route record carries an empty table name",
			RECORD
		)));
	}

	Ok(Tables { Presets, Profiles, Overlays })
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::RECORD::Const as RECORD;
use crate::Build::Resolution::Route::Table::{
	Overlay::TableOverlayRow as Overlay,
	Preset::TablePreset as Preset,
	Profile::TableProfile as Profile,
	Tables::TableTables as Tables,
};

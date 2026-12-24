//! # Build::Resolution::Route::Parse::Tables: Parse the Route record tables from

use std::{path::Path, sync::OnceLock};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Tables;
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
use crate::Build::Resolution::Route::Profile::For_Profile::Fn as For_Profile;
use crate::Build::Resolution::Route::Profile::All_Profiles::Fn as All_Profiles;
use crate::Build::Resolution::Route::Overlay::Resolve_Overlay::Fn as Resolve_Overlay;
use crate::Build::Resolution::Route::Overlay::For_Overlay::Fn as For_Overlay;
use crate::Build::Resolution::Route::Overlay::All_Overlays::Fn as All_Overlays;
use crate::Build::Resolution::Route::Output::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Resolution::Route::Output::Summary::Fn as Summary;

/// Parse the Route record tables from the authored table files under
/// `Element/Mountain/Configuration/Source/Route/Table/` (`Presets.rs`,
/// `Profiles.rs`, `Overlays.rs`).
///
/// # Errors
///
/// Returns `Enum::Refused` when a file is unreadable or a table is missing,
/// unclosed or malformed.
pub fn Fn(LandRoot:&Path) -> Type<Tables> {
	let Directory = LandRoot.join(RECORD);

	let PresetsAt = Directory.join("Presets.rs");

	let ProfilesAt = Directory.join("Profiles.rs");

	let OverlaysAt = Directory.join("Overlays.rs");

	let Read = |At:&Path| -> Type<String> {
		std::fs::read_to_string(At).map_err(|Cause| {
			Enum::Refused(format!(
				"Route record table {} unreadable: {Cause}",
				At.display()
			))
		})
	};

	let PresetsSource = Read(&PresetsAt)?;

	let ProfilesSource = Read(&ProfilesAt)?;

	let OverlaysSource = Read(&OverlaysAt)?;

	Ok(Tables {
		Presets:{
			let Eliminated:Vec<Preset> =
				Entries(&Strip_Comments(&Block(
					&PresetsSource,
					"Const",
					&PresetsAt,
				)?))
					.into_iter()
					.map(|Entry| {
						let Parts = Strings(&Entry);

						if Parts.len() != 6 {
							return Err(Enum::Refused(format!(
								"{}: PRESETS entry expects 6 strings, got {Parts:?}",
								PresetsAt.display()
							)));
						}

						Ok(Preset {
							Name:Parts[0].clone(),

							Shell:Parts[1].clone(),

							Workbench:Parts[2].clone(),

							ExtensionHost:Parts[3].clone(),

							Transport:Parts[4].clone(),

							Compile:Parts[5].clone(),
						})
					})
					.collect::<Result<Vec<_>, _>>()?;

			Eliminated
		},
		Profiles:{
			let Eliminated:Vec<Profile> =
				Entries(&Strip_Comments(&Block(
					&ProfilesSource,
					"Const",
					&ProfilesAt,
				)?))
					.into_iter()
					.map(|Entry| {
						let Parts = Strings(&Entry);

						if Parts.len() != 2 {
							return Err(Enum::Refused(format!(
								"{}: PROFILES entry expects 2 strings, got {Parts:?}",
								ProfilesAt.display()
							)));
						}

						Ok(Profile {
							Name:Parts[0].clone(),
							Preset:Parts[1].clone(),
						})
					})
					.collect::<Result<Vec<_>, _>>()?;

			Eliminated
		},
		Overlays:{
			let Eliminated:Vec<Overlay> =
				Entries(&Strip_Comments(&Block(
					&OverlaysSource,
					"Const",
					&OverlaysAt,
				)?))
					.into_iter()
					.map(|Entry| {
						let Parts = Strings(&Entry);

						match Parts.len() {
							2 => {
								Ok(Overlay {
									Name:Parts[0].clone(),

									Preset:Some(Parts[1].clone()),
								})
							},

							1 => {
								Ok(Overlay {
									Name:Parts[0].clone(),
									Preset:None,
								})
							},

							_ => {
								Err(Enum::Refused(format!(
									"{}: OVERLAYS entry expects 1 or 2 strings, got {Parts:?}",
									OverlaysAt.display()
								)))
							},
						}
					})
					.collect::<Result<Vec<_>, _>>()?;

			Eliminated
		},
	})
}

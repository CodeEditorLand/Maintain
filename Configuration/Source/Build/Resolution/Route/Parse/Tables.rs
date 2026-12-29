//! # Build::Resolution::Route::Parse::Tables: Parse the Route record tables from

/// Parse the Route record tables from the authored table files under
/// `Element/Common/Configuration/Source/Domain/Route/` (`Presets.rs`,
/// `Profiles.rs`, `Overlays.rs`), the one owner Mountain and Vine
/// re-export.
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
			let Eliminated:Vec<Preset> = Entries(&Strip_Comments(&Block(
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
			let Eliminated:Vec<Profile> = Entries(&Strip_Comments(&Block(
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

				Ok(Profile { Name:Parts[0].clone(), Preset:Parts[1].clone() })
			})
			.collect::<Result<Vec<_>, _>>()?;

			Eliminated
		},
		Overlays:{
			let Eliminated:Vec<Overlay> = Entries(&Strip_Comments(&Block(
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

					1 => Ok(Overlay { Name:Parts[0].clone(), Preset:None }),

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
use self::Fn as Tables;

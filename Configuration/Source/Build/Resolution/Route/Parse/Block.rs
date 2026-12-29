//! # Build::Resolution::Route::Parse::Block: Extract the `= [ ... ];` block after a `pub const <Name>` marker.

/// Extract the `= [ ... ];` block after a `pub const <Name>` marker in `File`.
pub(crate) fn Fn(Source:&str, Name:&str, File:&Path) -> Type<String> {
	let Marker = format!("pub const {Name}:");

	let At = Source.find(&Marker).ok_or_else(|| {
		Enum::Refused(format!("{}: missing table {Name}", File.display()))
	})?;

	let Rest = &Source[At..];

	let Start = Rest.find("= [").ok_or_else(|| {
		Enum::Refused(format!("{}: table {Name} has no `= [`", File.display()))
	})?;

	let Body = &Rest[Start + 3..];

	let mut Depth:usize = 1;

	let mut End = None;

	for (Index, Char) in Body.char_indices() {
		match Char {
			'[' => Depth += 1,

			']' => {
				Depth -= 1;

				if Depth == 0 {
					End = Some(Index);

					break;
				}
			},

			_ => {},
		}
	}

	let End = End.ok_or_else(|| {
		Enum::Refused(format!("{}: table {Name} is not closed", File.display()))
	})?;

	Ok(Body[..End].to_string())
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
			EXTRA_PROFILES::Const as EXTRA_PROFILES,
			Entries::Fn as Entries,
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
use self::Fn as Block;

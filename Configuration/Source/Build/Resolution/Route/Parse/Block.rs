//! # Build::Resolution::Route::Parse::Block: Extract the `= [ ... ];` block after a `pub const <Name>` marker.

/// Extract the `= [ ... ];` block after a `pub const <Name>` marker in `File`.
pub(crate) fn Fn(Source:&str, Name:&str, File:&Path) -> Type<String> {
	let Marker = format!("pub const {Name}:");

	let At = Source.find(&Marker).ok_or_else(|| {
		Enum::Refused(format!("{}: missing table {Name}", File.display()))
	})?;

	let Rest = &Source[At..];

	let Start = Rest.find("= [").ok_or_else(|| {
		Enum::Refused(format!(
			"{}: table {Name} has no `= [`",
			File.display()
		))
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
		Enum::Refused(format!(
			"{}: table {Name} is not closed",
			File.display()
		))
	})?;

	Ok(Body[..End].to_string())
}

use std::{path::Path, sync::OnceLock};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Block;
use crate::Build::Resolution::Route::Table::Preset::Struct as Preset;
use crate::Build::Resolution::Route::Table::Profile::Struct as Profile;
use crate::Build::Resolution::Route::Table::Overlay::Struct as Overlay;
use crate::Build::Resolution::Route::Table::Tables::Struct as Tables;
use crate::Build::Resolution::Route::Table::Route_Row::Struct as Route_Row;
use crate::Build::Resolution::Route::Table::Overlay_Row::Struct as Overlay_Row;
use crate::Build::Resolution::Route::Parse::EXTRA_PROFILES::Const as EXTRA_PROFILES;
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
use crate::Build::Resolution::Route::Parse::Tables::Fn as Tables;

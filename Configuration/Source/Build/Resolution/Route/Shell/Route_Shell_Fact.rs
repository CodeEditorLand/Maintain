//! # Build::Resolution::Route::Shell::Route_Shell_Fact: Load the reflected `routeShell.json` fact from the Land root once.

use std::{path::Path, sync::OnceLock};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Route_Shell_Fact;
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

/// Load the reflected `routeShell.json` fact from the Land root once.
///
/// An absent, unreadable, empty or malformed fact yields an empty slice so the
/// callers fall back to the authored lists; a single warning is printed.
pub(crate) fn Fn() -> &'static [Common::RouteShell::Row::Row] {
	ROUTE_SHELL_FACT.get_or_init(|| {
		let Ok(Cwd) = std::env::current_dir() else {
			eprintln!(
				"Build::Resolution::Route: cannot read cwd; using authored shell table fallback"
			);

			return Vec::new();
		};

		for Relative in ROUTE_SHELL_FACT_PATHS {
			let At = Cwd.join(Relative);

			let Ok(Text) = std::fs::read_to_string(&At) else {
				continue;
			};

			match serde_json::from_str::<Vec<Common::RouteShell::Row::Row>>(
				&Text,
			) {
				Ok(Rows) if !Rows.is_empty() => return Rows,

				Ok(_) => {
					eprintln!(
						"Build::Resolution::Route: {} is empty; using authored shell table fallback",

						At.display()
					);

					return Vec::new();
				},

				Err(Cause) => {
					eprintln!(
						"Build::Resolution::Route: {} unreadable as routeShell fact ({Cause}); using authored shell table fallback",

						At.display()
					);

					return Vec::new();
				},
			}
		}

		eprintln!(
			"Build::Resolution::Route: routeShell.json not found from {}; using authored shell table fallback",

			Cwd.display()
		);

		Vec::new()
	})
}

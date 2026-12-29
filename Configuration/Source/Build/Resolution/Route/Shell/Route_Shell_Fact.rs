//! # Build::Resolution::Route::Shell::Route_Shell_Fact: Load the reflected route shell rows from the knowledge store once.

/// Load the reflected route shell rows from the knowledge store once.
///
/// An absent or unreadable store or an empty `Upstream::RouteShell` table
/// yields an empty slice so the callers fall back to the authored lists; a
/// single warning is printed. No JSON fact file is read.
pub(crate) fn Fn() -> &'static [Common::RouteShell::Row::Row] {
	ROUTE_SHELL_FACT.get_or_init(|| {
		let Ok(CWD) = std::env::current_dir() else {
			Hosted::BestEffort_Stderr!(
				"Build::Resolution::Route: cannot read cwd; using authored shell table fallback"
			);

			return Vec::new();
		};

		for Relative in ROUTE_SHELL_FACT_PATHS {
			let At = CWD.join(Relative);

			if !At.is_file() {
				continue;
			}

			match Store::Upstream::RouteShell::Read(&At) {
				Ok(Rows) if !Rows.is_empty() => {
					return Rows
						.into_iter()
						.map(|Each| Common::RouteShell::Row::Row {
							Variant:Each.Variant,

							Page:Each.Page,

							RouteID:Each.RouteID,

							Routes:Each.Routes,

							Boot:Each.Boot,

							PackName:Each.PackName,

							Desktop:Each.Desktop,

							Origin:Each.Origin,
						})
						.collect();
				},

				Ok(_) => {
					Hosted::BestEffort_Stderr!(
						"Build::Resolution::Route: {} route shell table is empty; using authored shell table fallback",

						At.display()
					);

					return Vec::new();
				},

				Err(Cause) => {
					Hosted::BestEffort_Stderr!(
						"Build::Resolution::Route: {} unreadable as route shell rows ({Cause}); using authored shell table fallback",

						At.display()
					);

					return Vec::new();
				},
			}
		}

		Hosted::BestEffort_Stderr!(
			"Build::Resolution::Route: knowledge store with route shell rows not found from {}; using authored shell table fallback",

			CWD.display()
		);

		Vec::new()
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
use self::Fn as Route_Shell_Fact;

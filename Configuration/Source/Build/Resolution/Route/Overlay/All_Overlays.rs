//! # Build::Resolution::Route::Overlay::All_Overlays: Map every overlay onto its Route/Variant row (none discarded, including the

/// Map every overlay onto its Route/Variant row (none discarded, including the
/// `Production.<Base>` sibling files).
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Overlay_Row>> {
	let Tables = Tables(LandRoot)?;

	let mut Names:Vec<String> =
		Tables.Overlays.iter().map(|Each| Each.Name.clone()).collect();

	for Entry in &Tables.Overlays {
		let Sibling = format!("Production.{}", Entry.Name);

		if !Names.contains(&Sibling) && Entry.Name != "Production" {
			Names.push(Sibling);
		}
	}

	Names.sort();

	let mut Out:Vec<Overlay_Row> = Vec::new();

	for Name in Names {
		let (Preset, Row) =
			Resolve_Overlay(&Tables, &Name).ok_or_else(|| {
				Enum::Refused(format!(
					"{RECORD}: overlay {Name} does not resolve"
				))
			})?;

		Out.push(Overlay_Row { Overlay:Name, Preset, Row });
	}

	Ok(Out)
}

use std::{path::Path, sync::OnceLock};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Route::{
		Output::{Environment_Pairs::Fn as Environment_Pairs, Summary::Fn as Summary},
		Overlay::{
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
use self::Fn as All_Overlays;

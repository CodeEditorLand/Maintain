//! # Build::Resolution::Variant::Route::Route_Env: Resolve a `Pages --Variant` value to the Route record env for Sky's astro

/// Resolve a `Pages --Variant` value to the Route record env for Sky's astro
/// build.
///
/// # Errors
///
/// Returns `Enum::Refused` when the value is neither empty, a Wind route id
/// (`R1`..`R43`), a Wind preset, nor one of the ten shell names.
pub fn Fn(Name:&str) -> Type<Vec<(&'static str, String)>> {
	let Trimmed = Name.trim();

	if Trimmed.is_empty() {
		return Ok(Vec::new());
	}

	if let Some(Route) = Canonical_Route(Trimmed) {
		return Ok(vec![("LandRoute", Route)]);
	}

	if let Some(Shell) = Find_Shell(Trimmed) {
		return Ok(vec![
			("LandRoute", Route_Of(Shell).to_string()),
			("Variant", Shell.to_string()),
		]);
	}

	Err(Enum::Refused(format!(
		"Unknown Variant '{Trimmed}'. Known variants: {}; routes: R1-R43; presets: {}",
		Shells().join(", "),
		Presets().join(", "),
	)))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Variant::{
		Flavor::{
			Default_Flavor::Fn as Default_Flavor,
			Exclusive::Const as Exclusive,
			Find_Shell::Fn as Find_Shell,
			Flavors::Const as Flavors,
			Looks_Like_Flavor::Fn as Looks_Like_Flavor,
			Parse_Flavor::Fn as Parse_Flavor,
			Validate_Flavor::Fn as Validate_Flavor,
		},
		Overlay::{Apply_Overlay::Fn as Apply_Overlay, Unquote::Fn as Unquote},
		Resolution::{
			Default_Profile::Fn as Default_Profile,
			Print::Fn as Print,
			Resolution::Struct as Resolution,
			Resolve::Fn as Resolve,
		},
		Route::{
			Canonical_Route::Fn as Canonical_Route,
			Presets::List as Presets,
			Route_Of::Fn as Route_Of,
			Shells::Fn as Shells,
		},
		Shell::{
			Apply_Shell::Fn as Apply_Shell,
			Digest_Of::Fn as Digest_Of,
			Shell_Page::Fn as Shell_Page,
			Workbench_Entry::Fn as Workbench_Entry,
		},
	},
};
use self::Fn as Route_Env;

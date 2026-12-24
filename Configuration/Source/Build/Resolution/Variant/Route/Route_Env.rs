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
		Presets.join(", "),
	)))
}

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Route_Env;
use crate::Build::Resolution::Variant::Route::Shells::Fn as Shells;
use crate::Build::Resolution::Variant::Route::Presets::Const as Presets;
use crate::Build::Resolution::Variant::Route::Route_Of::Fn as Route_Of;
use crate::Build::Resolution::Variant::Route::Canonical_Route::Fn as Canonical_Route;
use crate::Build::Resolution::Variant::Flavor::Exclusive::Const as Exclusive;
use crate::Build::Resolution::Variant::Flavor::Flavors::Const as Flavors;
use crate::Build::Resolution::Variant::Flavor::Find_Shell::Fn as Find_Shell;
use crate::Build::Resolution::Variant::Flavor::Looks_Like_Flavor::Fn as Looks_Like_Flavor;
use crate::Build::Resolution::Variant::Flavor::Parse_Flavor::Fn as Parse_Flavor;
use crate::Build::Resolution::Variant::Flavor::Default_Flavor::Fn as Default_Flavor;
use crate::Build::Resolution::Variant::Flavor::Validate_Flavor::Fn as Validate_Flavor;
use crate::Build::Resolution::Variant::Resolution::Resolution::Struct as Resolution;
use crate::Build::Resolution::Variant::Resolution::Resolve::Fn as Resolve;
use crate::Build::Resolution::Variant::Resolution::Print::Fn as Print;
use crate::Build::Resolution::Variant::Resolution::Default_Profile::Fn as Default_Profile;
use crate::Build::Resolution::Variant::Overlay::Apply_Overlay::Fn as Apply_Overlay;
use crate::Build::Resolution::Variant::Overlay::Unquote::Fn as Unquote;
use crate::Build::Resolution::Variant::Shell::Apply_Shell::Fn as Apply_Shell;
use crate::Build::Resolution::Variant::Shell::Workbench_Entry::Fn as Workbench_Entry;
use crate::Build::Resolution::Variant::Shell::Shell_Page::Fn as Shell_Page;
use crate::Build::Resolution::Variant::Shell::Digest_Of::Fn as Digest_Of;

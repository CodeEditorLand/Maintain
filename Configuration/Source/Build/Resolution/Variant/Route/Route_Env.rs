//! # Build::Resolution::Variant::Route::Route_Env: resolve a `Pages --Variant` value to the Route record env for Sky's astro build

/// Resolve a `Pages --Variant` value to the Route record env for Sky's astro
/// build.
///
/// # Errors
///
/// Returns `Enum::Refused` when the value is neither empty, a Wind route id
/// (`R1`..`R43`), a Wind preset, nor one of the ten shell names.
pub fn Fn(Name: &str) -> ErrorResultType<Vec<(&'static str, String)>> {
	let Trimmed = Name.trim();

	if Trimmed.is_empty() {
		return Ok(Vec::new());
	}

	if let Some(Route) = Canonical_Route(Trimmed) {
		return Ok(vec![(Common::Domain::Route::Environment::Route, Route)]);
	}

	if let Some(Shell) = Find_Shell(Trimmed) {
		return Ok(vec![
			(
				Common::Domain::Route::Environment::Route,
				Route_Of(Shell).to_string(),
			),
			("Variant", Shell.to_string()),
		]);
	}

	Err(RuntimeErrorEnum::Refused(format!(
		"Unknown Variant '{Trimmed}'. Known variants: {}; routes: R1-R43; presets: {}",
		Shells().join(", "),
		Presets().join(", "),
	)))
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::Resolution::Variant::{
	Flavor::Find_Shell::Fn as Find_Shell,
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
		Resolve::Fn as Resolve,
	},
	Route::{
		Canonical_Route::Fn as Canonical_Route,
		Presets::List as Presets,
		Route_Of::Fn as Route_Of,
		Shells::Fn as Shells,
	},
};
use self::Fn as Route_Env;

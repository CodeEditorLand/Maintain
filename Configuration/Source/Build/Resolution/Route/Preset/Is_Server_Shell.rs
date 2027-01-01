//! # Build.Resolution.Route.Preset.Is_Server_Shell: whether a preset's shell builds the server tree

/// Whether a route preset's shell builds the Rest server tree rather than the
/// Tauri/Electron desktop path.
///
/// The decision is the preset row's `Shell` dimension (`Browser` or `Node`),
/// not a hand-kept list of preset names: a new browser or node preset is
/// classified the moment its row exists. `Maintain Build` uses this to choose
/// the Rest server branch and `Gate` uses it to reject a `-reactor` variation
/// of a server-shell profile, which would otherwise publish a Reactor feature
/// set that no Rest binary compiles.
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub(crate) fn Fn(LandRoot: &Path, Preset: &str) -> ErrorResultType<bool> {
	let Some(Row) = super::Preset_Row::Fn(LandRoot, Preset)? else {
		return Ok(false);
	};

	Ok(crate::Build::Resolution::Route::Output::Features::Is_Rest_Shell(
		&Row.Shell,
	))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

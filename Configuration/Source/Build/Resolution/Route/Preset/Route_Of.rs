//! # Build::Resolution::Route::Preset::Route_Of: the representative Wind route id of a shell variant from the reflected `RouteShell` rows

/// The representative Wind route id of a shell variant, read from the
/// reflected `Upstream::RouteShell` store rows (`Row.RouteID` looked up by
/// `Variant`); the one canonical fallback table
/// (`Common::Domain::RouteShell::Fallback_Route`) when the store table is
/// absent/unreadable; `R3` for an unknown shell.
pub fn Fn(Shell: &str) -> &'static str {
	if let Some((_, Route)) =
		Shell_Routes().iter().find(|(Variant, _)| Variant == Shell)
	{
		return *Route;
	}

	Common::Domain::RouteShell::Fallback_Route(Shell).unwrap_or("R3")
}

use super::Shell_Routes::Fn as Shell_Routes;

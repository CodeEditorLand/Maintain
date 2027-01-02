//! # Build::Resolution::Variant::Route::Route_Of: the representative Wind route id of a shell variant from the reflected `RouteShell` rows

/// The representative Wind route id of a shell variant, read from the
/// reflected `Upstream::RouteShell` store rows (authored fallback when
/// absent); owned by `Build::Resolution::Route`.
pub fn Fn(Shell: &str) -> &'static str {
	crate::Build::Resolution::Route::Preset::Route_Of::Fn(Shell)
}

use crate::Build::Resolution::Variant::Resolution::Resolution::ResolutionResolutionRow as Resolution;
use self::Fn as Route_Of;

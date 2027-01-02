//! # Build::Resolution::Variant::Route::Shells: the ten shell variants reflected from Sky's `RouteShell.ts` `ShellTable`

/// The ten shell variants reflected from Sky's `Source/Shell/RouteShell.ts`
/// `ShellTable` into `Target/Knowledge.redb` (`Upstream::RouteShell` rows;
/// authored fallback when the store table is absent); owned by
/// `Build::Resolution::Route`.
pub fn Fn() -> &'static [String] {
	crate::Build::Resolution::Route::Preset::Shells::Fn()
}

use crate::Build::Resolution::Variant::Resolution::Resolution::ResolutionResolutionRow as Resolution;
use self::Fn as Shells;

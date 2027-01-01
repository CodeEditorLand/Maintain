//! # Build::Resolution::Route::Preset::Shells: The ten shell variants reflected from Sky's `Source/Shell/RouteShell.ts`

/// The ten shell variants reflected from Sky's `Source/Shell/RouteShell.ts`
/// `ShellTable` into `Target/Knowledge.redb` (`Upstream::RouteShell` rows; the
/// mapping onto Wind's single Route manifest); the authored pair table when
/// the store table is absent/unreadable. Derived from the one `Shell_Routes`
/// owner so the names and their representative route ids can never drift.
pub fn Fn() -> &'static [String] {

	static SHELLS:OnceLock<Vec<String>> = OnceLock::new();

	SHELLS.get_or_init(|| {
		Shell_Routes()
			.iter()
			.map(|(Variant, _)| Variant.clone())
			.collect()
	})
}

use std::sync::OnceLock;

use super::Shell_Routes::Fn as Shell_Routes;

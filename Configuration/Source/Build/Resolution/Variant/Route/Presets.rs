//! # Build::Resolution::Variant::Route::Presets: the Wind route preset names derived from the one canonical route owner

/// The Wind route preset names, derived from the one canonical route owner
/// (`Common::Domain::Route::Routes::All_Presets::Fn`).
pub fn List() -> &'static [String] {
	crate::Build::Resolution::Route::Preset::Presets::List()
}

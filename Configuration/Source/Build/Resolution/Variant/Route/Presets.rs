//! # Build::Resolution::Variant::Route::Presets: Wind route presets (the `LandRoute` names other than `R1`..`R43`); owned by

/// The Wind route preset names, derived from the one canonical route owner
/// (`Common::Domain::Route::Routes::All_Presets`).
pub fn List() -> &'static [String] {

	crate::Build::Resolution::Route::Preset::Presets::List()
}

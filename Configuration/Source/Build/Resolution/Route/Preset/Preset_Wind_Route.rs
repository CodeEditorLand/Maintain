//! # Build::Resolution::Route::Preset::Preset_Wind_Route: The representative Wind route id for a Mountain preset.

/// The representative Wind route id for a Mountain preset, read from the one
/// canonical route owner (`Common::Domain::Route::Routes::Representative_Of::Fn`;
/// unknown preset names fall back to `R3`).
pub fn Fn(Preset: &str) -> &'static str {
	Common::Domain::Route::Routes::Representative_Of::Fn(Preset)
}

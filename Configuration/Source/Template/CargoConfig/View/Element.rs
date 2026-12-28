//! # Template::CargoConfig::View::Element: compose an Element config with only its hot tables

/// Compose an Element config: only its `[profile.dev.package.<hot>]` tables.
///
/// The shared block stays in the workspace root so Cargo does not concatenate
/// a second copy of every `rustflags` array or resolve a second `target-dir`.
///
/// # Errors
///
/// Returns an error when the hot tables cannot be parsed.
pub fn Fn(Hot:&str) -> Result<String, String> {

	super::super::Compose::Hot_Text::Fn(Hot)
}

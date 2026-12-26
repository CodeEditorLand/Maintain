//! # Template::CargoConfig::View::Text: compose the shared head, hot tables and shared tail

/// Compose the shared head, `Hot` tables and shared tail into one TOML text.
///
/// # Errors
///
/// Returns an error when a TOML source cannot be parsed.
pub fn Fn(Hot:&str) -> Result<String, String> {

	super::super::Compose::Compose::Fn(Hot)
}
